use crate::model::{
    BIOS_BOOT_MIB, ESP_SIZE_MIB, FirmwareMode, InstallConfig, InstallTargetMode, MIN_ROOT_BYTES,
    PlannedAction, RollbackAction, format_bytes,
};
use crate::probe::{get_fs_uuid, get_partuuid, parse_partition_number};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MOUNT_ROOT: &str = "/mnt/kyokai-target";
pub const ROLLBACK_DIR: &str = "/tmp/kyokai-rollback";
pub const JOURNAL_FILE: &str = "/tmp/kyokai-rollback/journal.json";
pub const BTRFS_OPTS: &str = "noatime,compress=zstd:3,space_cache=v2,discard=async";

#[derive(Debug, Clone)]
pub struct PreparedStorage {
    pub root_partition: String,
    pub root_uuid: String,
    pub boot_partition: String,
    pub boot_uuid: String,
    pub boot_partuuid: String,
    pub windows_esp_partuuid: Option<String>,
    pub shared_esp: bool,
    pub disk_path: String,
}

#[derive(Debug, Default)]
pub struct RollbackStack {
    actions: Vec<RollbackAction>,
    pub backed_up_disks: Vec<String>,
}

impl RollbackStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, action: RollbackAction) {
        self.actions.push(action);
        let _ = self.persist();
    }

    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }

    pub fn actions(&self) -> &[RollbackAction] {
        &self.actions
    }

    pub fn clear_committed(&mut self) {
        self.actions.clear();
        self.backed_up_disks.clear();
        let _ = fs::remove_file(JOURNAL_FILE);
    }

    pub fn persist(&self) -> Result<(), String> {
        fs::create_dir_all(ROLLBACK_DIR)
            .map_err(|e| format!("Failed to create rollback directory: {}", e))?;
        let data = serde_json::to_string_pretty(&self.actions)
            .map_err(|e| format!("Failed to serialize rollback journal: {}", e))?;
        fs::write(JOURNAL_FILE, data)
            .map_err(|e| format!("Failed to write rollback journal: {}", e))
    }

    pub fn load_from_disk() -> Option<Self> {
        let raw = fs::read_to_string(JOURNAL_FILE).ok()?;
        let actions: Vec<RollbackAction> = serde_json::from_str(&raw).ok()?;
        if actions.is_empty() {
            return None;
        }
        Some(Self {
            actions,
            backed_up_disks: Vec::new(),
        })
    }

    pub fn rollback_all(&mut self, dry_run: bool, log: &mut dyn FnMut(String)) -> Vec<String> {
        let mut errors = Vec::new();
        let mut remaining = std::mem::take(&mut self.actions);
        remaining.reverse();
        if !dry_run && !remaining.is_empty() {
            let _ = Command::new("sync").status();
        }
        for action in remaining {
            match execute_rollback_action(&action, dry_run, log) {
                Ok(()) => {}
                Err(e) => {
                    log(format!("Rollback warning: {}", e));
                    errors.push(e);
                }
            }
        }
        self.backed_up_disks.clear();
        if !dry_run {
            let _ = fs::remove_file(JOURNAL_FILE);
        }
        errors
    }
}

fn execute_rollback_action(
    action: &RollbackAction,
    dry_run: bool,
    log: &mut dyn FnMut(String),
) -> Result<(), String> {
    match action {
        RollbackAction::Unmount { mountpoint } => {
            log(format!("Rollback: unmounting {}", mountpoint.display()));
            if dry_run {
                return Ok(());
            }
            if !mountpoint.exists() {
                return Ok(());
            }
            let status = Command::new("umount")
                .args(["-R", &mountpoint.to_string_lossy()])
                .status();
            match status {
                Ok(s) if s.success() => Ok(()),
                _ => {
                    let lazy = Command::new("umount")
                        .args(["-l", &mountpoint.to_string_lossy()])
                        .status();
                    match lazy {
                        Ok(s) if s.success() => Ok(()),
                        _ => Err(format!("Could not unmount {}", mountpoint.display())),
                    }
                }
            }
        }
        RollbackAction::RestorePartitionTable {
            disk_path,
            backup_path,
            pt_type,
        } => {
            log(format!(
                "Rollback: restoring {} partition table on {} from {}",
                pt_type,
                disk_path,
                backup_path.display()
            ));
            if dry_run {
                return Ok(());
            }
            if pt_type == "none" {
                let _ = Command::new("wipefs").args(["-a", disk_path]).status();
                let _ = Command::new("sgdisk").args(["--zap-all", disk_path]).status();
                let _ = Command::new("partprobe").arg(disk_path).status();
                let _ = Command::new("udevadm").arg("settle").status();
                return Ok(());
            }
            if !backup_path.exists() {
                return Err(format!("Backup file missing: {}", backup_path.display()));
            }
            let ok = if pt_type == "gpt" && backup_path.extension().and_then(|e| e.to_str()) == Some("gpt") {
                Command::new("sgdisk")
                    .args([
                        &format!("--load-backup={}", backup_path.to_string_lossy()),
                        disk_path,
                    ])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else {
                let dump = fs::read(backup_path)
                    .map_err(|e| format!("Failed to read dump {}: {}", backup_path.display(), e))?;
                let mut child = Command::new("sfdisk")
                    .args(["--force", disk_path])
                    .stdin(std::process::Stdio::piped())
                    .spawn()
                    .map_err(|e| format!("Failed to spawn sfdisk: {}", e))?;
                if let Some(mut stdin) = child.stdin.take() {
                    use std::io::Write;
                    stdin
                        .write_all(&dump)
                        .map_err(|e| format!("Failed to feed sfdisk dump: {}", e))?;
                }
                child.wait().map(|s| s.success()).unwrap_or(false)
            };
            let _ = Command::new("partprobe").arg(disk_path).status();
            let _ = Command::new("udevadm").arg("settle").status();
            if ok {
                Ok(())
            } else {
                Err(format!("Failed to restore partition table on {}", disk_path))
            }
        }
        RollbackAction::RemoveDirIfCreated { path } => {
            log(format!("Rollback: removing directory {}", path.display()));
            if dry_run {
                return Ok(());
            }
            if path.exists() {
                let _ = fs::remove_dir(path);
            }
            Ok(())
        }
        RollbackAction::RemoveFileIfCreated { path } => {
            log(format!("Rollback: removing file {}", path.display()));
            if dry_run {
                return Ok(());
            }
            if path.exists() {
                fs::remove_file(path)
                    .map_err(|e| format!("Failed to remove {}: {}", path.display(), e))?;
            }
            Ok(())
        }
    }
}

pub fn build_plan(config: &InstallConfig) -> Vec<PlannedAction> {
    let mut actions = Vec::new();
    let target = match &config.target {
        Some(t) => t,
        None => return actions,
    };
    actions.push(PlannedAction {
        stage: "Safety Backup",
        detail: format!(
            "Backup partition table of {} to {} before any write",
            target.disk_path(),
            ROLLBACK_DIR
        ),
        destructive: false,
    });
    match target {
        InstallTargetMode::UseFreeSpace {
            disk_path,
            size_bytes,
            windows_esp,
            ..
        } => {
            if let Some(win_esp) = windows_esp {
                actions.push(PlannedAction {
                    stage: "Dual-Boot Safe",
                    detail: format!(
                        "Windows ESP {} stays untouched; Limine will chainload Windows Boot Manager",
                        win_esp
                    ),
                    destructive: false,
                });
            }
            actions.push(PlannedAction {
                stage: "Partitioning",
                detail: format!(
                    "Carve {} MiB FAT32 boot partition + Btrfs root inside {} unallocated space on {}",
                    ESP_SIZE_MIB,
                    format_bytes(*size_bytes),
                    disk_path
                ),
                destructive: false,
            });
        }
        InstallTargetMode::WipeEntireDisk {
            disk_path,
            size_bytes,
        } => {
            actions.push(PlannedAction {
                stage: "Partitioning",
                detail: format!(
                    "Erase all data on {} ({}) and create GPT with {} MiB FAT32 boot + Btrfs root",
                    disk_path,
                    format_bytes(*size_bytes),
                    ESP_SIZE_MIB
                ),
                destructive: true,
            });
        }
        InstallTargetMode::CustomPartitioned {
            root_partition,
            efi_partition,
            format_efi,
            windows_esp,
            ..
        } => {
            if let Some(esp) = efi_partition {
                actions.push(PlannedAction {
                    stage: "Boot Partition",
                    detail: if *format_efi {
                        format!("Format {} as FAT32 boot partition", esp)
                    } else {
                        format!("Reuse {} without formatting", esp)
                    },
                    destructive: *format_efi,
                });
            }
            if let Some(win_esp) = windows_esp {
                actions.push(PlannedAction {
                    stage: "Dual-Boot Safe",
                    detail: format!("Add Limine chainload entry for Windows ESP {}", win_esp),
                    destructive: false,
                });
            }
            actions.push(PlannedAction {
                stage: "Root Format",
                detail: format!("Format {} as Btrfs (KYOKAI_ROOT)", root_partition),
                destructive: true,
            });
        }
    }
    let mut subvols = "@, @home, @log, @pkg".to_string();
    if config.enable_snapper {
        subvols.push_str(", @snapshots");
    }
    actions.push(PlannedAction {
        stage: "Btrfs zstd:3",
        detail: format!("Create subvolumes ({}) mounted with {}", subvols, BTRFS_OPTS),
        destructive: false,
    });
    actions.push(PlannedAction {
        stage: "Base & Audio",
        detail: format!(
            "Install kernel {}, firmware, PipeWire + WirePlumber, NetworkManager, fastfetch",
            config.kernel.package()
        ),
        destructive: false,
    });
    actions.push(PlannedAction {
        stage: "GPU & Desktop",
        detail: format!(
            "Install {} driver stack and {} environment",
            config.gpu.label(),
            config.desktop_id
        ),
        destructive: false,
    });
    actions.push(PlannedAction {
        stage: "Mirrors",
        detail: "Probe Arch mirrors and pick top 5 fastest (using #1 fastest for pacstrap)".to_string(),
        destructive: false,
    });
    actions.push(PlannedAction {
        stage: "Anti-Bloat",
        detail: if config.enable_snapper {
            "zram, earlyoom, irqbalance, ananicy-cpp, journald 128M, paccache, btrfs timers, Snapper (1-2 Limine entries)"
                .to_string()
        } else {
            "zram, earlyoom, irqbalance, ananicy-cpp, journald 128M, paccache, btrfs timers".to_string()
        },
        destructive: false,
    });
    actions.push(PlannedAction {
        stage: "Limine Boot",
        detail: format!(
            "Install Limine for {} with KyokaiLinux entry (timeout {}s)",
            config.firmware.label(),
            config.limine_timeout
        ),
        destructive: false,
    });
    actions
}

pub fn validate_target(target: &InstallTargetMode) -> Result<(), String> {
    match target {
        InstallTargetMode::UseFreeSpace { size_bytes, .. } => {
            if *size_bytes < MIN_ROOT_BYTES + ESP_SIZE_MIB * 1024 * 1024 {
                return Err(format!(
                    "Unallocated space must be at least {}",
                    format_bytes(MIN_ROOT_BYTES + ESP_SIZE_MIB * 1024 * 1024)
                ));
            }
            Ok(())
        }
        InstallTargetMode::WipeEntireDisk { size_bytes, .. } => {
            if *size_bytes < MIN_ROOT_BYTES {
                return Err(format!(
                    "Disk must be at least {}",
                    format_bytes(MIN_ROOT_BYTES)
                ));
            }
            Ok(())
        }
        InstallTargetMode::CustomPartitioned { root_partition, .. } => {
            if root_partition.trim().is_empty() {
                return Err("No root partition selected".to_string());
            }
            Ok(())
        }
    }
}

pub fn backup_partition_table(
    disk_path: &str,
    pt_type: &str,
    rollback: &mut RollbackStack,
    dry_run: bool,
    log: &mut dyn FnMut(String),
) -> Result<PathBuf, String> {
    if rollback.backed_up_disks.iter().any(|d| d == disk_path) {
        return Ok(PathBuf::from(ROLLBACK_DIR));
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let safe_name = disk_path.trim_start_matches('/').replace('/', "_");
    let backup_path = if pt_type == "gpt" {
        PathBuf::from(format!("{}/{}-{}.gpt", ROLLBACK_DIR, safe_name, ts))
    } else {
        PathBuf::from(format!("{}/{}-{}.sfdisk", ROLLBACK_DIR, safe_name, ts))
    };
    log(format!(
        "Backing up {} ({}) partition table -> {}",
        disk_path,
        pt_type,
        backup_path.display()
    ));
    if dry_run {
        rollback.backed_up_disks.push(disk_path.to_string());
        rollback.push(RollbackAction::RestorePartitionTable {
            disk_path: disk_path.to_string(),
            backup_path: backup_path.clone(),
            pt_type: pt_type.to_string(),
        });
        return Ok(backup_path);
    }
    fs::create_dir_all(ROLLBACK_DIR)
        .map_err(|e| format!("Cannot create rollback dir: {}", e))?;
    if pt_type == "gpt" {
        let status = Command::new("sgdisk")
            .args([
                &format!("--backup={}", backup_path.to_string_lossy()),
                disk_path,
            ])
            .status()
            .map_err(|e| format!("sgdisk backup failed to start: {}", e))?;
        if !status.success() {
            return Err(format!("sgdisk backup failed on {}", disk_path));
        }
    } else if pt_type != "none" {
        let out = Command::new("sfdisk")
            .args(["--dump", disk_path])
            .output()
            .map_err(|e| format!("sfdisk dump failed: {}", e))?;
        if !out.status.success() {
            return Err(format!("sfdisk dump failed on {}", disk_path));
        }
        fs::write(&backup_path, &out.stdout)
            .map_err(|e| format!("Failed to save sfdisk backup: {}", e))?;
    }
    rollback.backed_up_disks.push(disk_path.to_string());
    rollback.push(RollbackAction::RestorePartitionTable {
        disk_path: disk_path.to_string(),
        backup_path: backup_path.clone(),
        pt_type: pt_type.to_string(),
    });
    Ok(backup_path)
}

pub fn partition_path_for_number(disk_path: &str, number: u32) -> String {
    let last = disk_path.chars().last().unwrap_or('a');
    if last.is_ascii_digit() {
        format!("{}p{}", disk_path, number)
    } else {
        format!("{}{}", disk_path, number)
    }
}

fn next_free_gpt_number(disk_path: &str) -> Result<u32, String> {
    let out = Command::new("sgdisk")
        .args(["-p", disk_path])
        .output()
        .map_err(|e| format!("sgdisk -p failed: {}", e))?;
    if !out.status.success() {
        return Err(format!("sgdisk -p returned error for {}", disk_path));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut used = Vec::new();
    let mut after_header = false;
    for line in text.lines() {
        if line.trim_start().starts_with("Number") {
            after_header = true;
            continue;
        }
        if after_header {
            if let Some(tok) = line.split_whitespace().next() {
                if let Ok(n) = tok.parse::<u32>() {
                    used.push(n);
                }
            }
        }
    }
    for n in 1..=128 {
        if !used.contains(&n) {
            return Ok(n);
        }
    }
    Err("No free GPT partition slots left on disk".to_string())
}

fn run_checked(program: &str, args: &[&str], log: &mut dyn FnMut(String)) -> Result<(), String> {
    log(format!("$ {} {}", program, args.join(" ")));
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to execute {}: {}", program, e))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Err(format!(
            "{} failed ({}): {}{}",
            program,
            out.status,
            stderr.trim(),
            if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                ""
            }
        ));
    }
    Ok(())
}

fn wait_for_node(path: &str) -> Result<(), String> {
    for _ in 0..40 {
        if Path::new(path).exists() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(125));
    }
    Err(format!("Device node {} did not appear after partitioning", path))
}

pub fn prepare_storage(
    config: &InstallConfig,
    disk_pt_type: &str,
    rollback: &mut RollbackStack,
    dry_run: bool,
    log: &mut dyn FnMut(String),
) -> Result<PreparedStorage, String> {
    let target = config
        .target
        .as_ref()
        .ok_or_else(|| "No installation target selected".to_string())?;
    validate_target(target)?;
    let disk_path = target.disk_path().to_string();
    backup_partition_table(&disk_path, disk_pt_type, rollback, dry_run, log)?;
    let mut windows_esp_partuuid = None;
    let mut shared_esp = false;
    let (boot_partition, root_partition, format_boot) = match target {
        InstallTargetMode::WipeEntireDisk { disk_path, .. } => {
            log(format!("Creating clean GPT layout on {}", disk_path));
            if dry_run {
                (
                    partition_path_for_number(disk_path, if config.firmware == FirmwareMode::Uefi { 1 } else { 2 }),
                    partition_path_for_number(disk_path, if config.firmware == FirmwareMode::Uefi { 2 } else { 3 }),
                    true,
                )
            } else {
                run_checked("wipefs", &["-a", disk_path], log)?;
                run_checked("sgdisk", &["--zap-all", disk_path], log)?;
                let (boot_num, root_num) = if config.firmware == FirmwareMode::Uefi {
                    run_checked(
                        "sgdisk",
                        &[
                            &format!("-n=1:0:+{}M", ESP_SIZE_MIB),
                            "-t=1:ef00",
                            "-c=1:KYOKAI_ESP",
                            "-n=2:0:0",
                            "-t=2:8300",
                            "-c=2:KYOKAI_ROOT",
                            disk_path,
                        ],
                        log,
                    )?;
                    (1, 2)
                } else {
                    run_checked(
                        "sgdisk",
                        &[
                            &format!("-n=1:0:+{}M", BIOS_BOOT_MIB),
                            "-t=1:ef02",
                            "-c=1:KYOKAI_BIOS",
                            &format!("-n=2:0:+{}M", ESP_SIZE_MIB),
                            "-t=2:ef00",
                            "-c=2:KYOKAI_BOOT",
                            "-n=3:0:0",
                            "-t=3:8300",
                            "-c=3:KYOKAI_ROOT",
                            disk_path,
                        ],
                        log,
                    )?;
                    (2, 3)
                };
                let _ = Command::new("partprobe").arg(disk_path).status();
                let _ = Command::new("udevadm").arg("settle").status();
                let bp = partition_path_for_number(disk_path, boot_num);
                let rp = partition_path_for_number(disk_path, root_num);
                wait_for_node(&bp)?;
                wait_for_node(&rp)?;
                (bp, rp, true)
            }
        }
        InstallTargetMode::UseFreeSpace {
            disk_path,
            start_bytes,
            end_bytes,
            windows_esp,
            ..
        } => {
            if let Some(win_esp) = windows_esp {
                windows_esp_partuuid = if dry_run {
                    Some("00000000-0000-0000-0000-000000000000".to_string())
                } else {
                    get_partuuid(win_esp)
                };
            }
            if dry_run {
                let bp = partition_path_for_number(disk_path, 5);
                let rp = partition_path_for_number(disk_path, 6);
                (bp, rp, true)
            } else {
                if disk_pt_type != "gpt" && disk_pt_type != "none" {
                    return Err(
                        "Automatic free-space carving requires a GPT disk (use cfdisk for MBR disks)"
                            .to_string(),
                    );
                }
                if disk_pt_type == "none" {
                    run_checked("sgdisk", &["--zap-all", disk_path], log)?;
                }
                let start_sec = start_bytes.div_ceil(512);
                let end_sec = end_bytes / 512;
                let esp_sectors = ESP_SIZE_MIB * 1024 * 1024 / 512;
                let mut cursor_sec = start_sec;
                if config.firmware == FirmwareMode::Bios {
                    let bios_num = next_free_gpt_number(disk_path)?;
                    let bios_end = cursor_sec + BIOS_BOOT_MIB * 1024 * 1024 / 512 - 1;
                    run_checked(
                        "sgdisk",
                        &[
                            &format!("-n={}:{}:{}", bios_num, cursor_sec, bios_end),
                            &format!("-t={}:ef02", bios_num),
                            &format!("-c={}:KYOKAI_BIOS", bios_num),
                            disk_path,
                        ],
                        log,
                    )?;
                    cursor_sec = bios_end + 1;
                }
                let boot_num = next_free_gpt_number(disk_path)?;
                let boot_end = cursor_sec + esp_sectors - 1;
                run_checked(
                    "sgdisk",
                    &[
                        &format!("-n={}:{}:{}", boot_num, cursor_sec, boot_end),
                        &format!("-t={}:ef00", boot_num),
                        &format!("-c={}:KYOKAI_ESP", boot_num),
                        disk_path,
                    ],
                    log,
                )?;
                let root_start = boot_end + 1;
                let root_num = next_free_gpt_number(disk_path)?;
                run_checked(
                    "sgdisk",
                    &[
                        &format!("-n={}:{}:{}", root_num, root_start, end_sec.saturating_sub(1)),
                        &format!("-t={}:8300", root_num),
                        &format!("-c={}:KYOKAI_ROOT", root_num),
                        disk_path,
                    ],
                    log,
                )?;
                let _ = Command::new("partprobe").arg(disk_path).status();
                let _ = Command::new("udevadm").arg("settle").status();
                let bp = partition_path_for_number(disk_path, boot_num);
                let rp = partition_path_for_number(disk_path, root_num);
                wait_for_node(&bp)?;
                wait_for_node(&rp)?;
                (bp, rp, true)
            }
        }
        InstallTargetMode::CustomPartitioned {
            root_partition,
            efi_partition,
            format_efi,
            windows_esp,
            ..
        } => {
            if let Some(win_esp) = windows_esp {
                windows_esp_partuuid = if dry_run {
                    Some("00000000-0000-0000-0000-000000000000".to_string())
                } else {
                    get_partuuid(win_esp)
                };
            }
            let bp = efi_partition
                .clone()
                .ok_or_else(|| "Limine requires a FAT32 boot/ESP partition".to_string())?;
            shared_esp = !*format_efi;
            (bp, root_partition.clone(), *format_efi)
        }
    };
    if format_boot {
        if dry_run {
            log(format!("[dry-run] mkfs.fat -F32 -n KYOKAI_ESP {}", boot_partition));
        } else {
            run_checked(
                "mkfs.fat",
                &["-F32", "-n", "KYOKAI_ESP", &boot_partition],
                log,
            )?;
        }
    }
    if dry_run {
        log(format!("[dry-run] mkfs.btrfs -f -L KYOKAI_ROOT {}", root_partition));
        log(format!(
            "[dry-run] create subvolumes @, @home, @log, @pkg{} with {}",
            if config.enable_snapper { ", @snapshots" } else { "" },
            BTRFS_OPTS
        ));
        return Ok(PreparedStorage {
            root_partition,
            root_uuid: "11111111-2222-3333-4444-555555555555".to_string(),
            boot_partition,
            boot_uuid: "AAAA-BBBB".to_string(),
            boot_partuuid: "66666666-7777-8888-9999-000000000000".to_string(),
            windows_esp_partuuid,
            shared_esp,
            disk_path,
        });
    }
    run_checked(
        "mkfs.btrfs",
        &["-f", "-L", "KYOKAI_ROOT", &root_partition],
        log,
    )?;
    let root_path = PathBuf::from(MOUNT_ROOT);
    fs::create_dir_all(&root_path)
        .map_err(|e| format!("Failed to create {}: {}", MOUNT_ROOT, e))?;
    rollback.push(RollbackAction::RemoveDirIfCreated {
        path: root_path.clone(),
    });
    run_checked("mount", &[&root_partition, MOUNT_ROOT], log)?;
    rollback.push(RollbackAction::Unmount {
        mountpoint: root_path.clone(),
    });
    let mut subvols = vec!["@", "@home", "@log", "@pkg"];
    if config.enable_snapper {
        subvols.push("@snapshots");
    }
    for sv in &subvols {
        run_checked(
            "btrfs",
            &["subvolume", "create", &format!("{}/{}", MOUNT_ROOT, sv)],
            log,
        )?;
    }
    run_checked("umount", &[MOUNT_ROOT], log)?;
    if let Some(pos) = rollback
        .actions
        .iter()
        .rposition(|a| matches!(a, RollbackAction::Unmount { mountpoint } if mountpoint == &root_path))
    {
        rollback.actions.remove(pos);
        let _ = rollback.persist();
    }
    run_checked(
        "mount",
        &[
            "-o",
            &format!("subvol=@,{}", BTRFS_OPTS),
            &root_partition,
            MOUNT_ROOT,
        ],
        log,
    )?;
    rollback.push(RollbackAction::Unmount {
        mountpoint: root_path.clone(),
    });
    let dirs = [
        format!("{}/home", MOUNT_ROOT),
        format!("{}/var/log", MOUNT_ROOT),
        format!("{}/var/cache/pacman/pkg", MOUNT_ROOT),
        format!("{}/boot", MOUNT_ROOT),
    ];
    for d in &dirs {
        fs::create_dir_all(d).map_err(|e| format!("Failed to create {}: {}", d, e))?;
    }
    if config.enable_snapper {
        fs::create_dir_all(format!("{}/.snapshots", MOUNT_ROOT))
            .map_err(|e| format!("Failed to create .snapshots: {}", e))?;
    }
    let mounts: Vec<(&str, String)> = {
        let mut m = vec![
            ("@home", format!("{}/home", MOUNT_ROOT)),
            ("@log", format!("{}/var/log", MOUNT_ROOT)),
            ("@pkg", format!("{}/var/cache/pacman/pkg", MOUNT_ROOT)),
        ];
        if config.enable_snapper {
            m.push(("@snapshots", format!("{}/.snapshots", MOUNT_ROOT)));
        }
        m
    };
    for (sv, target_dir) in mounts {
        run_checked(
            "mount",
            &[
                "-o",
                &format!("subvol={},{}", sv, BTRFS_OPTS),
                &root_partition,
                &target_dir,
            ],
            log,
        )?;
        rollback.push(RollbackAction::Unmount {
            mountpoint: PathBuf::from(target_dir),
        });
    }
    run_checked("mount", &[&boot_partition, &format!("{}/boot", MOUNT_ROOT)], log)?;
    rollback.push(RollbackAction::Unmount {
        mountpoint: PathBuf::from(format!("{}/boot", MOUNT_ROOT)),
    });
    let root_uuid = get_fs_uuid(&root_partition)
        .ok_or_else(|| format!("Could not determine UUID of {}", root_partition))?;
    let boot_uuid = get_fs_uuid(&boot_partition)
        .ok_or_else(|| format!("Could not determine UUID of {}", boot_partition))?;
    let boot_partuuid = get_partuuid(&boot_partition)
        .ok_or_else(|| format!("Could not determine PARTUUID of {}", boot_partition))?;
    let _ = parse_partition_number(&boot_partition);
    Ok(PreparedStorage {
        root_partition,
        root_uuid,
        boot_partition,
        boot_uuid,
        boot_partuuid,
        windows_esp_partuuid,
        shared_esp,
        disk_path,
    })
}
