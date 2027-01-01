use crate::catalog::{
    base_packages, gaming_packages, resolve_desktop_selection, resolve_gpu_packages,
};
use crate::disk::{BTRFS_OPTS, MOUNT_ROOT, PreparedStorage, RollbackStack, prepare_storage};
use crate::model::{
    FirmwareMode, GpuChoice, InstallConfig, KernelChoice, NetworkStack, OS_NAME, SystemProbe,
};
pub use kyokai_installer::BootMeta;
use kyokai_installer::{KYOKAI_ALIASES, KernelBootEntry, render_limine_conf};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const TPL_OS_RELEASE: &str = include_str!("../../system/os-release");
const TPL_LSB_RELEASE: &str = include_str!("../../system/lsb-release");
const TPL_ISSUE: &str = include_str!("../../system/issue");
const TPL_FASTFETCH_LOGO: &str = include_str!("../../system/fastfetch/logo.txt");
const TPL_FASTFETCH_LOGO_SMALL: &str = include_str!("../../system/fastfetch/logo-small.txt");
const TPL_FASTFETCH_LOGO_MEDIUM: &str = include_str!("../../system/fastfetch/logo-medium.txt");
const TPL_FASTFETCH_LOGO_LARGE: &str = include_str!("../../system/fastfetch/logo-large.txt");
const TPL_FASTFETCH_CONF: &str = include_str!("../../system/fastfetch/config.jsonc");
const TPL_FASTFETCH_CONF_SMALL: &str = include_str!("../../system/fastfetch/config-small.jsonc");
const TPL_FASTFETCH_CONF_MEDIUM: &str = include_str!("../../system/fastfetch/config-medium.jsonc");
const TPL_FASTFETCH_CONF_LARGE: &str = include_str!("../../system/fastfetch/config-large.jsonc");
const TPL_FASTFETCH_PROFILE: &str = include_str!("../../system/fastfetch/kyokai-fastfetch.sh");
const TPL_ZRAM_CONF: &str = include_str!("../../system/systemd/zram-generator.conf");
const TPL_JOURNALD_CONF: &str = include_str!("../../system/systemd/journald.conf.d/00-kyokai.conf");
const TPL_COREDUMP_CONF: &str = include_str!("../../system/systemd/coredump.conf.d/00-kyokai.conf");
const TPL_LOGIND_CONF: &str = include_str!("../../system/systemd/logind.conf.d/00-kyokai.conf");
const TPL_SYSTEM_CONF: &str = include_str!("../../system/systemd/system.conf.d/00-kyokai.conf");
const TPL_SYSCTL_CONF: &str = include_str!("../../system/sysctl.d/99-kyokai.conf");
const TPL_EARLYOOM_CONF: &str = include_str!("../../system/default/earlyoom");
const TPL_TMPFILES_CONF: &str = include_str!("../../system/tmpfiles.d/kyokai.conf");
const TPL_IO_UDEV_RULES: &str = include_str!("../../system/udev/rules.d/60-kyokai-io.rules");
const TPL_NFTABLES_CONF: &str = include_str!("../../system/nftables.conf");
const TPL_NM_MAC_CONF: &str = include_str!("../../system/NetworkManager/conf.d/30-kyokai-mac-rand.conf");
const TPL_IWD_CONF: &str = include_str!("../../system/iwd/main.conf");
const TPL_BOOTSPACE_HOOK: &str = include_str!("../../system/pacman.d/hooks/80-kyokai-bootspace.hook");
const TPL_LIMINE_HOOK: &str = include_str!("../../system/pacman.d/hooks/90-kyokai-limine.hook");
const TPL_PACCACHE_HOOK: &str = include_str!("../../system/pacman.d/hooks/95-kyokai-paccache.hook");
const TPL_OS_RELEASE_HOOK: &str = include_str!("../../system/pacman.d/hooks/96-kyokai-os-release.hook");
const TPL_OVL_INSTALL: &str = include_str!("../../system/initcpio/install/btrfs-ro-overlay");
const TPL_OVL_HOOK: &str = include_str!("../../system/initcpio/hooks/btrfs-ro-overlay");
const TPL_SCRUB_SVC: &str = include_str!("../../system/systemd/timers/kyokai-btrfs-scrub.service");
const TPL_SCRUB_TMR: &str = include_str!("../../system/systemd/timers/kyokai-btrfs-scrub.timer");
const TPL_BAL_SVC: &str = include_str!("../../system/systemd/timers/kyokai-btrfs-balance.service");
const TPL_BAL_TMR: &str = include_str!("../../system/systemd/timers/kyokai-btrfs-balance.timer");
const TPL_CLN_SVC: &str = include_str!("../../system/systemd/timers/kyokai-cleanup.service");
const TPL_CLN_TMR: &str = include_str!("../../system/systemd/timers/kyokai-cleanup.timer");

pub fn generate_fstab(storage: &PreparedStorage, enable_snapper: bool, total_ram_mib: u64) -> String {
    let tmp_mib = (total_ram_mib / 4).clamp(256, 4096);
    let mut out = String::new();
    out.push_str(&format!(
        "UUID={} / btrfs rw,subvol=@,{} 0 0\n",
        storage.root_uuid, BTRFS_OPTS
    ));
    out.push_str(&format!(
        "UUID={} /home btrfs rw,subvol=@home,{} 0 0\n",
        storage.root_uuid, BTRFS_OPTS
    ));
    out.push_str(&format!(
        "UUID={} /var/log btrfs rw,subvol=@log,{} 0 0\n",
        storage.root_uuid, BTRFS_OPTS
    ));
    out.push_str(&format!(
        "UUID={} /var/cache/pacman/pkg btrfs rw,subvol=@pkg,{} 0 0\n",
        storage.root_uuid, BTRFS_OPTS
    ));
    if enable_snapper {
        out.push_str(&format!(
            "UUID={} /.snapshots btrfs rw,subvol=@snapshots,{} 0 0\n",
            storage.root_uuid, BTRFS_OPTS
        ));
    }
    out.push_str(&format!(
        "UUID={} /boot vfat rw,relatime,fmask=0077,dmask=0077,codepage=437,iocharset=ascii,shortname=mixed,utf8,errors=remount-ro 0 2\n",
        storage.boot_uuid
    ));
    out.push_str(&format!(
        "tmpfs /tmp tmpfs defaults,nosuid,nodev,size={}M 0 0\n",
        tmp_mib
    ));
    out
}

pub fn generate_limine_conf(meta: &BootMeta, include_lts: bool) -> String {
    let mut entries = vec![KernelBootEntry {
        name: meta
            .kernel_vmlinuz
            .strip_prefix("vmlinuz-")
            .unwrap_or("linux")
            .to_string(),
        vmlinuz: meta.kernel_vmlinuz.clone(),
        initramfs: meta.kernel_initramfs.clone(),
    }];
    if include_lts && entries[0].name != "linux-lts" {
        entries.push(KernelBootEntry {
            name: "linux-lts".to_string(),
            vmlinuz: "vmlinuz-linux-lts".to_string(),
            initramfs: "initramfs-linux-lts.img".to_string(),
        });
    }
    render_limine_conf(meta, &entries, &[])
}

#[cfg(test)]
pub fn generate_os_release() -> &'static str {
    TPL_OS_RELEASE
}

#[cfg(test)]
pub fn generate_fastfetch_logo() -> &'static str {
    TPL_FASTFETCH_LOGO
}

#[cfg(test)]
pub fn generate_fastfetch_config() -> &'static str {
    TPL_FASTFETCH_CONF
}

pub fn generate_lowram_sysctl() -> &'static str {
    "vm.vfs_cache_pressure = 100\nvm.dirty_bytes = 67108864\nvm.dirty_background_bytes = 16777216\nvm.min_free_kbytes = 16384\n"
}

pub fn generate_lowram_zram() -> &'static str {
    "[zram0]\nzram-size = ram\n"
}

pub fn generate_lowram_journald() -> &'static str {
    "[Journal]\nSystemMaxUse=96M\nRuntimeMaxUse=24M\n"
}

pub fn generate_cachyos_mirrorlist() -> &'static str {
    "Server = https://mirror.cachyos.org/repo/$arch/$repo\nServer = https://cdn77.cachyos.org/repo/$arch/$repo\n"
}

pub fn generate_pacman_conf(with_cachyos: bool, with_multilib: bool) -> String {
    let cachyos = if with_cachyos {
        "[cachyos]\nInclude = /etc/pacman.d/cachyos-mirrorlist\n\n"
    } else {
        ""
    };
    let multilib = if with_multilib {
        "\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n"
    } else {
        ""
    };
    format!(
        "[options]\nHoldPkg = pacman glibc\nArchitecture = auto\nColor\nParallelDownloads = 8\nCheckSpace\nILoveCandy\nSigLevel = Required DatabaseOptional\nLocalFileSigLevel = Optional\n\n{}[core]\nInclude = /etc/pacman.d/mirrorlist\n\n[extra]\nInclude = /etc/pacman.d/mirrorlist\n{}",
        cachyos, multilib
    )
}

#[cfg(test)]
pub fn generate_bootspace_hook() -> &'static str {
    TPL_BOOTSPACE_HOOK
}

pub fn generate_snapper_config() -> &'static str {
    "SUBVOLUME=\"/\"\nFSTYPE=\"btrfs\"\nQGROUP=\"\"\nSPACE_LIMIT=\"0.0\"\nFREE_LIMIT=\"0.0\"\nALLOW_USERS=\"\"\nALLOW_GROUPS=\"wheel\"\nSYNC_ACL=\"no\"\nBACKGROUND_COMPARISON=\"yes\"\nNUMBER_CLEANUP=\"yes\"\nNUMBER_MIN_AGE=\"1800\"\nNUMBER_LIMIT=\"5\"\nNUMBER_LIMIT_IMPORTANT=\"5\"\nTIMELINE_CREATE=\"no\"\nTIMELINE_CLEANUP=\"yes\"\nTIMELINE_MIN_AGE=\"1800\"\nTIMELINE_LIMIT_HOURLY=\"0\"\nTIMELINE_LIMIT_DAILY=\"3\"\nTIMELINE_LIMIT_WEEKLY=\"1\"\nTIMELINE_LIMIT_MONTHLY=\"0\"\nTIMELINE_LIMIT_YEARLY=\"0\"\nEMPTY_PRE_POST_CLEANUP=\"yes\"\nEMPTY_PRE_POST_MIN_AGE=\"1800\"\n"
}

pub fn generate_greetd_config(session_cmd: &str) -> String {
    format!(
        "[terminal]\nvt = 1\n\n[default_session]\ncommand = \"tuigreet --time --remember --cmd {}\"\nuser = \"greeter\"\n",
        session_cmd
    )
}

pub fn dm_enable_script(dm: &str) -> String {
    if dm == "ly" {
        "systemctl disable getty@tty2.service 2>/dev/null || true\nsystemctl enable ly@tty2.service\n".to_string()
    } else {
        format!("systemctl enable {}.service\n", dm)
    }
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::SeqCst) {
        Err("Installation cancelled by user".to_string())
    } else {
        Ok(())
    }
}

fn run_cmd(program: &str, args: &[&str], log: &mut dyn FnMut(String)) -> Result<(), String> {
    log(format!("$ {} {}", program, args.join(" ")));
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to start {}: {}", program, e))?;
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

fn chroot_cmd(script: &str, log: &mut dyn FnMut(String)) -> Result<(), String> {
    let out = Command::new("arch-chroot")
        .args([MOUNT_ROOT, "sh", "-c", script])
        .output()
        .map_err(|e| format!("Failed to execute arch-chroot: {}", e))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Err(format!(
            "chroot step failed ({}): {}{}",
            out.status,
            stderr.trim(),
            if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                ""
            }
        ));
    }
    let out_text = String::from_utf8_lossy(&out.stdout);
    for line in out_text.lines().take(6) {
        if !line.trim().is_empty() {
            log(line.trim().to_string());
        }
    }
    Ok(())
}

fn chroot_chpasswd(entries: &str) -> Result<(), String> {
    let mut child = Command::new("arch-chroot")
        .args([MOUNT_ROOT, "chpasswd"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to launch chpasswd: {}", e))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(entries.as_bytes())
            .map_err(|e| format!("Failed to send credentials to chpasswd: {}", e))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("Failed waiting for chpasswd: {}", e))?;
    if !out.status.success() {
        return Err(format!(
            "chpasswd failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn write_target(rel: &str, content: &str) -> Result<(), String> {
    let full = Path::new(MOUNT_ROOT).join(rel.trim_start_matches('/'));
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {}", parent.display(), e))?;
    }
    fs::write(&full, content).map_err(|e| format!("Failed to write {}: {}", full.display(), e))
}

fn patch_mkinitcpio_hooks() -> Result<(), String> {
    let conf_path = Path::new(MOUNT_ROOT).join("etc/mkinitcpio.conf");
    let raw = fs::read_to_string(&conf_path)
        .map_err(|e| format!("Failed to read mkinitcpio.conf: {}", e))?;
    let mut lines = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("MODULES=(")
            && let Some(inner) = rest.strip_suffix(')')
        {
            let mut mods: Vec<&str> = inner.split_whitespace().collect();
            if !mods.contains(&"btrfs") {
                mods.push("btrfs");
            }
            if !mods.contains(&"overlay") {
                mods.push("overlay");
            }
            lines.push(format!("MODULES=({})", mods.join(" ")));
        } else if let Some(rest) = trimmed.strip_prefix("HOOKS=(")
            && let Some(inner) = rest.strip_suffix(')')
        {
            let mut hooks: Vec<&str> = inner
                .split_whitespace()
                .filter(|h| *h != "fsck")
                .collect();
            if !hooks.contains(&"btrfs-ro-overlay") {
                hooks.push("btrfs-ro-overlay");
            }
            lines.push(format!("HOOKS=({})", hooks.join(" ")));
        } else {
            lines.push(line.to_string());
        }
    }
    fs::write(&conf_path, lines.join("\n") + "\n")
        .map_err(|e| format!("Failed to write mkinitcpio.conf: {}", e))
}

fn ucode_filename(vendor: &str) -> Option<String> {
    match vendor {
        "intel" => Some("intel-ucode.img".to_string()),
        "amd" => Some("amd-ucode.img".to_string()),
        _ => None,
    }
}

fn nvidia_cmdline(choice: GpuChoice) -> &'static str {
    match choice {
        GpuChoice::NvidiaOpen | GpuChoice::HybridIntelNvidia | GpuChoice::HybridAmdNvidia => {
            "nvidia_drm.modeset=1"
        }
        _ => "",
    }
}

fn is_cachyos_only_pkg(pkg: &str) -> bool {
    matches!(
        pkg,
        "linux-cachyos"
            | "linux-cachyos-headers"
            | "linux-cachyos-nvidia-open"
            | "cachyos-keyring"
            | "cachyos-mirrorlist"
            | "cachyos-ananicy-rules"
    )
}

pub fn run_install(
    config: &InstallConfig,
    probe: &SystemProbe,
    dry_run: bool,
    cancel: Arc<AtomicBool>,
    rollback: &mut RollbackStack,
    progress: &mut dyn FnMut(f64, String),
    log: &mut dyn FnMut(String),
) -> Result<(), String> {
    let target = config
        .target
        .as_ref()
        .ok_or_else(|| "No target selected".to_string())?;
    let disk_info = probe.disks.iter().find(|d| d.path == target.disk_path());
    let disk_pt_type = disk_info.map(|d| d.pt_type.as_str()).unwrap_or("gpt");
    let sector_size = disk_info.map(|d| d.sector_size).unwrap_or(512);
    let (desktop_pkgs, chosen_dm, greetd_cmd) = resolve_desktop_selection(&config.desktop_ids);
    let has_gui = config.desktop_ids.iter().any(|id| id != "minimal-tty");
    let use_cachyos = config.kernel == KernelChoice::LinuxCachyos;
    let use_multilib = config.gaming_preset;
    let include_lts = config.install_lts_backup && config.kernel != KernelChoice::LinuxLts;
    let mut pkgs: Vec<&str> = base_packages(
        config.kernel,
        &probe.cpu_vendor,
        config.enable_snapper,
        has_gui,
        config.network_stack,
    );
    if include_lts && !pkgs.contains(&"linux-lts") {
        pkgs.push("linux-lts");
    }
    for p in resolve_gpu_packages(config.gpu, config.kernel, include_lts) {
        if !pkgs.contains(&p) {
            pkgs.push(p);
        }
    }
    if config.gaming_preset {
        for p in gaming_packages(config.gpu, config.kernel) {
            if !pkgs.contains(&p) {
                pkgs.push(p);
            }
        }
    }
    for p in desktop_pkgs {
        if !pkgs.contains(&p) {
            pkgs.push(p);
        }
    }
    let stage1_pkgs: Vec<&str> = pkgs
        .iter()
        .copied()
        .filter(|p| !use_cachyos || !is_cachyos_only_pkg(p))
        .collect();
    let cachyos_pkgs: Vec<&str> = if use_cachyos {
        pkgs.iter()
            .copied()
            .filter(|p| is_cachyos_only_pkg(p))
            .collect()
    } else {
        Vec::new()
    };
    progress(0.05, "Preparing disk layout & safety backup".to_string());
    check_cancel(&cancel)?;
    let storage = prepare_storage(config, disk_pt_type, sector_size, rollback, dry_run, log)?;
    check_cancel(&cancel)?;
    log(format!(
        "Prepared root={} boot={} (partuuid={})",
        storage.root_partition, storage.boot_partition, storage.boot_partuuid
    ));
    progress(0.14, "Selecting fastest Arch mirrors".to_string());
    let mut ranked_mirrorlist = String::new();
    if dry_run {
        if let Some(m) = &config.selected_mirror_url {
            log(format!("[dry-run] using selected mirror {}", m));
        } else {
            log("[dry-run] ranking top 5 Arch mirrors by download speed".to_string());
        }
        if include_lts {
            log("[dry-run] adding backup linux-lts kernel".to_string());
        }
        if use_cachyos {
            log("[dry-run] enabling [cachyos] repo inside target chroot".to_string());
        }
        if use_multilib {
            log("[dry-run] enabling [multilib] and gaming preset".to_string());
        }
    } else if let Some(preferred) = &config.selected_mirror_url {
        let mut list = vec![kyokai_installer::RankedMirror {
            url: preferred.clone(),
            speed_bps: config.selected_mirror_speed_bps.unwrap_or(0),
        }];
        for fallback in kyokai_installer::DEFAULT_MIRRORS.iter().take(5) {
            if *fallback != preferred {
                list.push(kyokai_installer::RankedMirror {
                    url: (*fallback).to_string(),
                    speed_bps: 0,
                });
            }
        }
        list.truncate(5);
        log(format!("Selected mirror: {}", preferred));
        ranked_mirrorlist = crate::mirror::render_mirrorlist(&list);
        let _ = fs::write("/etc/pacman.d/mirrorlist", &ranked_mirrorlist);
    } else {
        let candidates = crate::mirror::collect_candidates();
        let top = crate::mirror::rank_mirrors(&candidates, 5);
        if !top.is_empty() {
            log(format!(
                "Top mirror: {} ({})",
                top[0].url,
                crate::mirror::format_speed(top[0].speed_bps)
            ));
            ranked_mirrorlist = crate::mirror::render_mirrorlist(&top);
            let _ = fs::write("/etc/pacman.d/mirrorlist", &ranked_mirrorlist);
        }
    }
    check_cancel(&cancel)?;
    progress(0.22, format!("Installing {} packages", stage1_pkgs.len()));
    if dry_run {
        log(format!(
            "[dry-run] pacstrap -K {} {}",
            MOUNT_ROOT,
            stage1_pkgs.join(" ")
        ));
        if !cachyos_pkgs.is_empty() {
            log(format!(
                "[dry-run] chroot pacman -Syu {}",
                cachyos_pkgs.join(" ")
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    } else if use_multilib {
        let tmp_conf = "/tmp/kyokai-pacman.conf";
        fs::write(tmp_conf, generate_pacman_conf(false, true))
            .map_err(|e| format!("Failed to write {}: {}", tmp_conf, e))?;
        let mut args = vec!["-K", "-C", tmp_conf, MOUNT_ROOT];
        args.extend(stage1_pkgs.iter().copied());
        let res = run_cmd("pacstrap", &args, log);
        let _ = fs::remove_file(tmp_conf);
        res?;
    } else {
        let mut args = vec!["-K", MOUNT_ROOT];
        args.extend(stage1_pkgs.iter().copied());
        run_cmd("pacstrap", &args, log)?;
    }
    check_cancel(&cancel)?;
    progress(0.55, "Writing fstab, firewall, MAC rand, and configs".to_string());
    let fstab = generate_fstab(&storage, config.enable_snapper, probe.total_ram_mib);
    let meta = BootMeta {
        kernel_vmlinuz: config.kernel.vmlinuz().to_string(),
        kernel_initramfs: config.kernel.initramfs().to_string(),
        root_uuid: storage.root_uuid.clone(),
        cpu_ucode: ucode_filename(&probe.cpu_vendor),
        extra_cmdline: nvidia_cmdline(config.gpu).to_string(),
        windows_esp_partuuid: storage.windows_esp_partuuid.clone(),
        timeout_secs: config.limine_timeout,
        enable_snapper: config.enable_snapper,
    };
    let limine_conf = generate_limine_conf(&meta, include_lts);
    if dry_run {
        log("[dry-run] writing /etc/fstab, nftables, MAC rand, low-RAM drop-ins, hooks, timers".to_string());
        log("[dry-run] writing /boot/limine.conf (with RAM rescue shell)".to_string());
        std::thread::sleep(std::time::Duration::from_millis(200));
    } else {
        write_target("/etc/fstab", &fstab)?;
        write_target("/etc/hostname", &format!("{}\n", config.hostname.trim()))?;
        write_target(
            "/etc/hosts",
            &format!(
                "127.0.0.1 localhost\n::1 localhost\n127.0.1.1 {}.localdomain {}\n",
                config.hostname.trim(),
                config.hostname.trim()
            ),
        )?;
        write_target("/etc/locale.gen", "en_US.UTF-8 UTF-8\n")?;
        write_target("/etc/locale.conf", "LANG=en_US.UTF-8\n")?;
        write_target("/etc/vconsole.conf", "KEYMAP=us\n")?;
        write_target("/usr/share/kyokai/os-release", TPL_OS_RELEASE)?;
        write_target("/usr/share/kyokai/lsb-release", TPL_LSB_RELEASE)?;
        write_target("/usr/share/kyokai/issue", TPL_ISSUE)?;
        write_target("/usr/lib/os-release", TPL_OS_RELEASE)?;
        write_target("/etc/lsb-release", TPL_LSB_RELEASE)?;
        write_target("/etc/issue", TPL_ISSUE)?;
        write_target("/etc/motd", "KyokaiLinux :: run kyokai-doctor\n")?;
        write_target("/etc/pacman.conf", &generate_pacman_conf(use_cachyos, use_multilib))?;
        if use_cachyos {
            write_target(
                "/etc/pacman.d/cachyos-mirrorlist",
                generate_cachyos_mirrorlist(),
            )?;
        }
        if !ranked_mirrorlist.is_empty() {
            write_target("/etc/pacman.d/mirrorlist", &ranked_mirrorlist)?;
        }
        let nft_conf = if config.enable_storage {
            let mut out = String::new();
            for line in TPL_NFTABLES_CONF.lines() {
                out.push_str(line);
                out.push('\n');
                if line.contains("udp dport 546 accept") {
                    out.push_str("        ip saddr { 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 } tcp dport 8090 accept\n");
                }
            }
            out
        } else {
            TPL_NFTABLES_CONF.to_string()
        };
        write_target("/etc/nftables.conf", &nft_conf)?;
        write_target("/etc/default/earlyoom", TPL_EARLYOOM_CONF)?;
        write_target("/etc/systemd/system.conf.d/00-kyokai.conf", TPL_SYSTEM_CONF)?;
        write_target("/etc/systemd/coredump.conf.d/00-kyokai.conf", TPL_COREDUMP_CONF)?;
        write_target("/etc/systemd/logind.conf.d/00-kyokai.conf", TPL_LOGIND_CONF)?;
        write_target("/etc/tmpfiles.d/kyokai.conf", TPL_TMPFILES_CONF)?;
        write_target("/etc/udev/rules.d/60-kyokai-io.rules", TPL_IO_UDEV_RULES)?;
        write_target("/etc/systemd/zram-generator.conf", TPL_ZRAM_CONF)?;
        write_target("/etc/systemd/journald.conf.d/00-kyokai.conf", TPL_JOURNALD_CONF)?;
        write_target("/etc/sysctl.d/99-kyokai.conf", TPL_SYSCTL_CONF)?;
        if probe.total_ram_mib < 4096 {
            write_target("/etc/sysctl.d/zz-kyokai-lowram.conf", generate_lowram_sysctl())?;
            write_target(
                "/etc/systemd/zram-generator.conf.d/10-kyokai-lowram.conf",
                generate_lowram_zram(),
            )?;
            write_target(
                "/etc/systemd/journald.conf.d/10-kyokai-lowram.conf",
                generate_lowram_journald(),
            )?;
        }
        if config.desktop_ids.iter().any(|id| id == "plasma") {
            write_target(
                "/etc/skel/.config/baloofilerc",
                "[Basic Settings]\nIndexing-Enabled=false\n",
            )?;
        }
        if config.desktop_ids.iter().any(|id| id == "gnome") {
            write_target(
                "/etc/xdg/autostart/org.freedesktop.Tracker3.Miner.Files.desktop",
                "[Desktop Entry]\nHidden=true\n",
            )?;
            write_target(
                "/etc/xdg/autostart/localsearch-3.desktop",
                "[Desktop Entry]\nHidden=true\n",
            )?;
        }
        match config.network_stack {
            NetworkStack::NetworkManager => {
                write_target(
                    "/etc/NetworkManager/conf.d/30-kyokai-mac-rand.conf",
                    TPL_NM_MAC_CONF,
                )?;
            }
            NetworkStack::SystemdNetworkdIwd => {
                write_target("/etc/iwd/main.conf", TPL_IWD_CONF)?;
                write_target(
                    "/etc/systemd/network/10-kyokai-wired.link",
                    "[Match]\nOriginalName=en* eth*\n\n[Link]\nNamePolicy=keep kernel database onboard slot path\nAlternativeNamesPolicy=database onboard slot path mac\nMACAddressPolicy=none\n",
                )?;
                write_target(
                    "/etc/systemd/network/10-kyokai-wireless.link",
                    "[Match]\nOriginalName=wl*\n\n[Link]\nNamePolicy=keep kernel database onboard slot path\nAlternativeNamesPolicy=database onboard slot path mac\nMACAddressPolicy=none\n",
                )?;
                write_target(
                    "/etc/systemd/network/20-wired.network",
                    "[Match]\nName=en* eth*\n\n[Network]\nDHCP=yes\nIPv6PrivacyExtensions=yes\nIgnoreCarrierLoss=3s\n\n[DHCPv4]\nRouteMetric=100\n",
                )?;
                write_target(
                    "/etc/systemd/network/25-wireless.network",
                    "[Match]\nName=wl*\n\n[Network]\nDHCP=yes\nIPv6PrivacyExtensions=yes\n\n[DHCPv4]\nRouteMetric=600\n",
                )?;
            }
        }
        write_target("/etc/kyokai/logo.txt", TPL_FASTFETCH_LOGO)?;
        write_target("/etc/kyokai/logo-small.txt", TPL_FASTFETCH_LOGO_SMALL)?;
        write_target("/etc/kyokai/logo-medium.txt", TPL_FASTFETCH_LOGO_MEDIUM)?;
        write_target("/etc/kyokai/logo-large.txt", TPL_FASTFETCH_LOGO_LARGE)?;
        write_target("/etc/fastfetch/config.jsonc", TPL_FASTFETCH_CONF)?;
        write_target("/etc/fastfetch/config-small.jsonc", TPL_FASTFETCH_CONF_SMALL)?;
        write_target("/etc/fastfetch/config-medium.jsonc", TPL_FASTFETCH_CONF_MEDIUM)?;
        write_target("/etc/fastfetch/config-large.jsonc", TPL_FASTFETCH_CONF_LARGE)?;
        write_target("/etc/profile.d/kyokai-fastfetch.sh", TPL_FASTFETCH_PROFILE)?;
        write_target(
            "/etc/skel/.bashrc",
            "export PATH=\"$HOME/.local/bin:$PATH\"\nalias clean='sudo kyokai-clean'\nalias snap='sudo kyokai-ctl snapshot-list'\n[ -r /etc/profile.d/kyokai-fastfetch.sh ] && . /etc/profile.d/kyokai-fastfetch.sh\nif [ -t 1 ] && [ -x /usr/local/bin/kyokai-welcome ]; then\n    /usr/local/bin/kyokai-welcome --once\nfi\n",
        )?;
        write_target(
            "/etc/profile.d/kyokai-welcome.sh",
            "case \"$-\" in\n    *i*)\n        if [ \"$(id -u)\" -ne 0 ] && [ -x /usr/local/bin/kyokai-welcome ]; then\n            /usr/local/bin/kyokai-welcome --once\n        fi\n        ;;\nesac\n",
        )?;
        write_target(
            "/etc/xdg/autostart/kyokai-welcome.desktop",
            "[Desktop Entry]\nType=Application\nName=KyokaiLinux Welcome\nExec=/usr/local/bin/kyokai-ctl welcome-desktop\nTerminal=false\nNoDisplay=true\n",
        )?;
        write_target("/etc/pacman.d/hooks/80-kyokai-bootspace.hook", TPL_BOOTSPACE_HOOK)?;
        write_target("/etc/pacman.d/hooks/90-kyokai-limine.hook", TPL_LIMINE_HOOK)?;
        write_target("/etc/pacman.d/hooks/95-kyokai-paccache.hook", TPL_PACCACHE_HOOK)?;
        write_target("/etc/pacman.d/hooks/96-kyokai-os-release.hook", TPL_OS_RELEASE_HOOK)?;
        if config.desktop_ids.iter().any(|id| id == "labwc") {
            write_target(
                "/etc/skel/.config/labwc/rc.xml",
                "<?xml version=\"1.0\"?>\n<labwc_config>\n  <keyboard>\n    <default/>\n    <keybind key=\"Print\">\n      <action name=\"Execute\" command=\"/usr/local/bin/kyokai-screenshot full\"/>\n    </keybind>\n    <keybind key=\"S-Print\">\n      <action name=\"Execute\" command=\"/usr/local/bin/kyokai-screenshot region\"/>\n    </keybind>\n    <keybind key=\"W-Return\">\n      <action name=\"Execute\" command=\"foot\"/>\n    </keybind>\n    <keybind key=\"A-Tab\">\n      <action name=\"NextWindow\"/>\n    </keybind>\n    <keybind key=\"A-F4\">\n      <action name=\"Close\"/>\n    </keybind>\n  </keyboard>\n</labwc_config>\n",
            )?;
            write_target(
                "/etc/skel/.config/labwc/autostart",
                "waybar >/dev/null 2>&1 &\n",
            )?;
        }
        if config.desktop_ids.iter().any(|id| id == "sway") {
            write_target(
                "/etc/sway/config.d/90-kyokai-screenshot.conf",
                "bindsym Print exec /usr/local/bin/kyokai-screenshot full\nbindsym Shift+Print exec /usr/local/bin/kyokai-screenshot region\n",
            )?;
        }
        if config.desktop_ids.iter().any(|id| id == "hyprland") {
            write_target(
                "/etc/skel/.config/hypr/kyokai-screenshot.conf",
                "bind = , Print, exec, /usr/local/bin/kyokai-screenshot full\nbind = SHIFT, Print, exec, /usr/local/bin/kyokai-screenshot region\n",
            )?;
        }
        if config.desktop_ids.iter().any(|id| id == "i3") {
            write_target(
                "/etc/skel/.config/i3/kyokai-screenshot.conf",
                "bindsym Print exec --no-startup-id /usr/local/bin/kyokai-screenshot full\nbindsym Shift+Print exec --no-startup-id /usr/local/bin/kyokai-screenshot region\n",
            )?;
        }
        if config.enable_storage {
            write_target(
                "/etc/systemd/system/kyokai-storage.service",
                &format!(
                    "[Unit]\nDescription=KyokaiLinux local Wi-Fi storage\nAfter=network-online.target\n\n[Service]\nType=simple\nUser={user}\nExecStart=/usr/local/bin/kyokai-storage serve --dir /srv/kyokai-storage --port 8090\nRestart=on-failure\nNoNewPrivileges=yes\nPrivateTmp=yes\nProtectSystem=strict\nReadWritePaths=/srv/kyokai-storage\n\n[Install]\nWantedBy=multi-user.target\n",
                    user = config.username.trim()
                ),
            )?;
        }
        write_target("/etc/systemd/system/kyokai-btrfs-scrub.service", TPL_SCRUB_SVC)?;
        write_target("/etc/systemd/system/kyokai-btrfs-scrub.timer", TPL_SCRUB_TMR)?;
        write_target("/etc/systemd/system/kyokai-btrfs-balance.service", TPL_BAL_SVC)?;
        write_target("/etc/systemd/system/kyokai-btrfs-balance.timer", TPL_BAL_TMR)?;
        write_target("/etc/systemd/system/kyokai-cleanup.service", TPL_CLN_SVC)?;
        write_target("/etc/systemd/system/kyokai-cleanup.timer", TPL_CLN_TMR)?;
        write_target(
            "/etc/kyokai/boot.json",
            &serde_json::to_string_pretty(&meta)
                .map_err(|e| format!("Failed to serialize boot meta: {}", e))?,
        )?;
        write_target("/boot/limine.conf", &limine_conf)?;
        write_target("/etc/initcpio/install/btrfs-ro-overlay", TPL_OVL_INSTALL)?;
        write_target("/etc/initcpio/hooks/btrfs-ro-overlay", TPL_OVL_HOOK)?;
        patch_mkinitcpio_hooks()?;
        if config.enable_snapper {
            write_target("/etc/snapper/configs/root", generate_snapper_config())?;
            write_target("/etc/conf.d/snapper", "SNAPPER_CONFIGS=\"root\"\n")?;
        }
        if chosen_dm == Some("greetd")
            && let Some(cmd) = greetd_cmd
        {
            write_target("/etc/greetd/config.toml", &generate_greetd_config(cmd))?;
        }
        let self_ctl = Path::new("/usr/local/bin/kyokai-ctl")
            .canonicalize()
            .map_err(|e| format!("kyokai-ctl missing on live ISO: {}", e))?;
        let dst = Path::new(MOUNT_ROOT).join("usr/local/bin/kyokai-ctl");
        if let Some(p) = dst.parent() {
            fs::create_dir_all(p)
                .map_err(|e| format!("Failed to create {}: {}", p.display(), e))?;
        }
        fs::copy(&self_ctl, &dst)
            .map_err(|e| format!("Failed to copy kyokai-ctl to target: {}", e))?;
        for (alias, _) in KYOKAI_ALIASES {
            let link = Path::new(MOUNT_ROOT).join(format!("usr/local/bin/{}", alias));
            let _ = fs::remove_file(&link);
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink("/usr/local/bin/kyokai-ctl", &link)
                    .map_err(|e| format!("Failed to create {} symlink: {}", alias, e))?;
            }
        }
        if matches!(
            config.gpu,
            GpuChoice::NvidiaOpen | GpuChoice::HybridIntelNvidia | GpuChoice::HybridAmdNvidia
        ) {
            write_target(
                "/etc/modprobe.d/kyokai-nvidia.conf",
                "blacklist nouveau\noptions nvidia_drm modeset=1 fbdev=1\n",
            )?;
        }
    }
    check_cancel(&cancel)?;
    progress(0.72, "Configuring timezone, user, audio, and services".to_string());
    if dry_run {
        log(format!(
            "[dry-run] timezone={}, user={}, network={}, nftables, timesyncd",
            config.timezone,
            config.username,
            config.network_stack.label()
        ));
        if let Some(dm) = chosen_dm {
            log(format!("[dry-run] enable display manager {}", dm));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    } else {
        if use_cachyos && !cachyos_pkgs.is_empty() {
            let cachy_script = format!(
                "pacman-key --recv-keys F3B607488DB35A47 --keyserver keyserver.ubuntu.com\n\
pacman-key --lsign-key F3B607488DB35A47\n\
pacman -Syu --noconfirm {}\n",
                cachyos_pkgs.join(" ")
            );
            chroot_cmd(&cachy_script, log)?;
        }
        let net_script = match config.network_stack {
            NetworkStack::NetworkManager => {
                "systemctl enable NetworkManager.service\nsystemctl disable NetworkManager-wait-online.service 2>/dev/null || true\n"
            }
            NetworkStack::SystemdNetworkdIwd => {
                "ln -sf /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf\nsystemctl enable systemd-networkd.service systemd-resolved.service iwd.service\nsystemctl disable systemd-networkd-wait-online.service 2>/dev/null || true\n"
            }
        };
        let mut chroot_script = format!(
            "ln -sf /usr/share/zoneinfo/{tz} /etc/localtime\n\
hwclock --systohc\n\
locale-gen\n\
mkinitcpio -P\n\
useradd -m -G wheel,audio,video,input,storage,network -s /bin/bash {user}\n\
echo '%wheel ALL=(ALL:ALL) ALL' > /etc/sudoers.d/10-wheel\n\
chmod 440 /etc/sudoers.d/10-wheel\n\
chmod 755 /usr/local/bin/kyokai-ctl\n\
mkdir -p /var/lib/kyokai\n\
pacman -Qqen | sort > /var/lib/kyokai/packages-latest.txt\n\
{net_script}\
systemctl enable nftables.service\n\
systemctl enable systemd-timesyncd.service\n\
systemctl enable earlyoom.service\n\
systemctl enable fstrim.timer\n\
systemctl enable kyokai-btrfs-scrub.timer\n\
systemctl enable kyokai-btrfs-balance.timer\n\
systemctl enable kyokai-cleanup.timer\n\
systemctl --global enable pipewire.service pipewire-pulse.service wireplumber.service\n",
            tz = config.timezone,
            user = config.username.trim(),
            net_script = net_script,
        );
        if use_cachyos {
            chroot_script.push_str("systemctl enable ananicy-cpp.service\n");
        }
        if config.desktop_ids.iter().any(|id| id == "gnome") {
            chroot_script.push_str(
                "systemctl --global mask tracker-miner-fs-3.service localsearch-3.service 2>/dev/null || true\n",
            );
        }
        if config.enable_snapper {
            chroot_script.push_str("systemctl enable snapper-cleanup.timer\n");
        }
        if config.enable_storage {
            chroot_script.push_str(&format!(
                "mkdir -p /srv/kyokai-storage\nchown -R {u}:{u} /srv/kyokai-storage\nln -sfn /srv/kyokai-storage /home/{u}/Storage\nchown -h {u}:{u} /home/{u}/Storage\nsystemctl enable kyokai-storage.service\n",
                u = config.username.trim()
            ));
        }
        if let Some(dm) = chosen_dm {
            chroot_script.push_str(&dm_enable_script(dm));
        }
        if config.gpu == GpuChoice::QemuVirtio {
            chroot_script.push_str("systemctl enable qemu-guest-agent.service\n");
        } else if config.gpu == GpuChoice::VmwareSvga {
            chroot_script.push_str("systemctl enable vmtoolsd.service\n");
        } else if config.gpu == GpuChoice::VirtualBox {
            chroot_script.push_str("systemctl enable vboxservice.service\n");
        }
        chroot_cmd(&chroot_script, log)?;
        let root_pw = if config.root_same_as_user {
            &config.password
        } else {
            &config.root_password
        };
        let cred_blob = format!(
            "{}:{}\nroot:{}\n",
            config.username.trim(),
            config.password,
            root_pw
        );
        chroot_chpasswd(&cred_blob)?;
    }
    check_cancel(&cancel)?;
    progress(0.88, format!("Installing Limine bootloader ({})", config.firmware.label()));
    if dry_run {
        log(format!(
            "[dry-run] install Limine onto {} (ESP {})",
            storage.disk_path, storage.boot_partition
        ));
        if storage.windows_esp_partuuid.is_some() {
            log("[dry-run] Windows chainload entry added to /boot/limine.conf".to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    } else {
        install_limine(config, &storage, log)?;
    }
    check_cancel(&cancel)?;
    progress(0.96, "Finalizing and unmounting cleanly".to_string());
    if !dry_run {
        let _ = Command::new("sync").output();
        let mut unmount_only = rollback.actions().to_vec();
        unmount_only.reverse();
        let mut umount_errs = Vec::new();
        for act in unmount_only {
            if let crate::model::RollbackAction::Unmount { mountpoint } = act {
                let ok = Command::new("umount")
                    .args(["-R", &mountpoint.to_string_lossy()])
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false);
                if !ok {
                    umount_errs.push(mountpoint.display().to_string());
                }
            }
        }
        if !umount_errs.is_empty() {
            log(format!(
                "Warning: could not cleanly unmount: {}",
                umount_errs.join(", ")
            ));
        }
    }
    rollback.clear_committed();
    progress(1.0, "Installation complete — KyokaiLinux".to_string());
    Ok(())
}

fn install_limine(
    config: &InstallConfig,
    storage: &PreparedStorage,
    log: &mut dyn FnMut(String),
) -> Result<(), String> {
    let limine_efi_src = Path::new(MOUNT_ROOT).join("usr/share/limine/BOOTX64.EFI");
    let limine_sys_src = Path::new(MOUNT_ROOT).join("usr/share/limine/limine-bios.sys");
    if config.firmware == FirmwareMode::Uefi {
        let efi_dir = if storage.shared_esp {
            Path::new(MOUNT_ROOT).join("boot/EFI/kyokai")
        } else {
            Path::new(MOUNT_ROOT).join("boot/EFI/BOOT")
        };
        fs::create_dir_all(&efi_dir)
            .map_err(|e| format!("Failed to create EFI dir: {}", e))?;
        let efi_dst = efi_dir.join("BOOTX64.EFI");
        fs::copy(&limine_efi_src, &efi_dst)
            .map_err(|e| format!("Failed to copy Limine BOOTX64.EFI: {}", e))?;
        let loader_path = if storage.shared_esp {
            "\\EFI\\kyokai\\BOOTX64.EFI"
        } else {
            "\\EFI\\BOOT\\BOOTX64.EFI"
        };
        let part_num = crate::probe::parse_partition_number(&storage.boot_partition).unwrap_or(1);
        let part_str = part_num.to_string();
        log(format!(
            "Registering UEFI boot entry for {} on {} partition {}",
            OS_NAME, storage.disk_path, part_str
        ));
        let _ = Command::new("efibootmgr")
            .args([
                "--create",
                "--disk",
                &storage.disk_path,
                "--part",
                &part_str,
                "--label",
                "Kyokai",
                "--loader",
                loader_path,
                "--unicode",
            ])
            .output();
    } else {
        let boot_limine = Path::new(MOUNT_ROOT).join("boot/limine");
        fs::create_dir_all(&boot_limine)
            .map_err(|e| format!("Failed to create /boot/limine: {}", e))?;
        fs::copy(&limine_sys_src, boot_limine.join("limine-bios.sys"))
            .map_err(|e| format!("Failed to copy limine-bios.sys: {}", e))?;
        run_cmd("limine", &["bios-install", &storage.disk_path], log)?;
    }
    Ok(())
}
