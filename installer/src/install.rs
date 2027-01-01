use crate::catalog::{
    DesktopSelectionPlan, base_packages, firmware_packages, gaming_packages, resolve_desktop_plan,
    resolve_gpu_packages,
};
use crate::desktop_cfg::*;
use crate::disk::{BTRFS_OPTS, MOUNT_ROOT, PreparedStorage, RollbackStack, prepare_storage};
use crate::i18n::UiLang;
use crate::model::{
    FirmwareMode, GpuChoice, InstallConfig, KernelChoice, NetworkStack, OS_NAME, SystemProbe,
};
use crate::state::InstallStats;
pub use kyokai_installer::BootMeta;
use kyokai_installer::{
    KYOKAI_ALIASES, KernelBootEntry, format_latency, patch_nftables_storage_rule,
    render_limine_conf,
};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const INSTALL_LOG_PATH: &str = "/tmp/kyokai-install.log";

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
const TPL_NM_MAC_CONF: &str =
    include_str!("../../system/NetworkManager/conf.d/30-kyokai-mac-rand.conf");
const TPL_IWD_CONF: &str = include_str!("../../system/iwd/main.conf");
const TPL_BOOTSPACE_HOOK: &str = include_str!("../../system/pacman.d/hooks/80-kyokai-bootspace.hook");
const TPL_LIMINE_HOOK: &str = include_str!("../../system/pacman.d/hooks/99-kyokai-limine.hook");
const TPL_PACCACHE_HOOK: &str = include_str!("../../system/pacman.d/hooks/95-kyokai-paccache.hook");
const TPL_OS_RELEASE_HOOK: &str =
    include_str!("../../system/pacman.d/hooks/96-kyokai-os-release.hook");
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

pub fn generate_greetd_config(_fallback_cmd: Option<&str>) -> String {
    "[terminal]\nvt = 1\n\n[default_session]\ncommand = \"tuigreet --time --remember --remember-session --sessions /usr/share/wayland-sessions --xsessions /usr/share/xsessions\"\nuser = \"greeter\"\n".to_string()
}

pub fn dm_enable_script(dm: &str) -> String {
    if dm == "ly" {
        "systemctl disable getty@tty2.service 2>/dev/null || true\nsystemctl enable ly@tty2.service\n"
            .to_string()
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

fn append_install_log(line: &str) {
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(INSTALL_LOG_PATH)
    {
        let _ = writeln!(f, "{}", line);
    }
}

pub fn parse_pacman_progress_line(line: &str) -> Option<(&'static str, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix("downloading ") {
        let item = rest.trim_end_matches("...").trim().to_string();
        return Some(("downloading", item));
    }
    if let Some(rest) = trimmed.strip_prefix("installing ") {
        let item = rest.trim_end_matches("...").trim().to_string();
        return Some(("installing", item));
    }
    if let Some(rest) = trimmed.strip_prefix("upgrading ") {
        let item = rest.trim_end_matches("...").trim().to_string();
        return Some(("installing", item));
    }
    if let Some(rest) = trimmed.strip_prefix("reinstalling ") {
        let item = rest.trim_end_matches("...").trim().to_string();
        return Some(("installing", item));
    }
    if trimmed.contains("checking keyring")
        || trimmed.contains("checking package integrity")
        || trimmed.contains("loading package files")
        || trimmed.contains("checking for file conflicts")
        || trimmed.contains("checking available disk space")
    {
        return Some(("verifying", trimmed.to_string()));
    }
    if trimmed.contains("Running post-transaction hooks") {
        return Some(("hooks", "post-transaction hooks".to_string()));
    }
    if let Some(rest) = trimmed.strip_prefix('(')
        && let Some((_, tail)) = rest.split_once(')')
    {
        let action = tail.trim();
        if let Some(name) = action.strip_prefix("installing ") {
            return Some(("installing", name.trim_end_matches("...").trim().to_string()));
        }
        if let Some(name) = action.strip_prefix("upgrading ") {
            return Some(("installing", name.trim_end_matches("...").trim().to_string()));
        }
    }
    if trimmed.starts_with(":: ") {
        let clean = trimmed.trim_start_matches(":: ").to_string();
        if clean.to_lowercase().contains("retriev") {
            return Some(("downloading", clean));
        }
        if clean.to_lowercase().contains("hook") {
            return Some(("hooks", clean));
        }
    }
    None
}

pub fn parse_pacman_total_pkgs(line: &str) -> Option<usize> {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("Packages (")
        && let Some((num_s, _)) = rest.split_once(')')
    {
        return num_s.trim().parse::<usize>().ok().filter(|n| *n > 0);
    }
    if let Some(rest) = trimmed.strip_prefix('(')
        && let Some((pair, _)) = rest.split_once(')')
        && let Some((_, total_s)) = pair.split_once('/')
    {
        return total_s.trim().parse::<usize>().ok().filter(|n| *n > 0);
    }
    None
}

fn dir_bytes_and_pkgs(dir: &Path) -> (u64, usize, String) {
    let mut bytes = 0u64;
    let mut pkgs = 0usize;
    let mut latest_name = String::new();
    let mut latest_mtime = std::time::UNIX_EPOCH;
    let Ok(rd) = fs::read_dir(dir) else {
        return (0, 0, latest_name);
    };
    for entry in rd.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        bytes = bytes.saturating_add(meta.len());
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".pkg.tar.zst") || name.ends_with(".pkg.tar.xz") {
            pkgs += 1;
        }
        if (name.ends_with(".part") || name.ends_with(".pkg.tar.zst") || name.ends_with(".pkg.tar.xz"))
            && let Ok(mt) = meta.modified()
            && mt >= latest_mtime
        {
            latest_mtime = mt;
            latest_name = name
                .trim_end_matches(".part")
                .trim_end_matches(".pkg.tar.zst")
                .trim_end_matches(".pkg.tar.xz")
                .to_string();
        }
    }
    (bytes, pkgs, latest_name)
}

fn count_installed_pacman_log(log_path: &Path) -> (usize, String) {
    let Ok(raw) = fs::read_to_string(log_path) else {
        return (0, String::new());
    };
    let mut count = 0usize;
    let mut last = String::new();
    for line in raw.lines() {
        if let Some(idx) = line.find("] [ALPM] installed ") {
            let pkg = line[idx + 19..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            count += 1;
            if !pkg.is_empty() {
                last = pkg;
            }
        } else if let Some(idx) = line.find("] [ALPM] upgraded ") {
            let pkg = line[idx + 18..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            count += 1;
            if !pkg.is_empty() {
                last = pkg;
            }
        }
    }
    (count, last)
}

struct PacmanTrackCfg<'a> {
    pkg_cache_dir: &'a Path,
    pacman_log_path: &'a Path,
    min_total: usize,
    base_progress: f64,
    span_progress: f64,
}

fn run_pacman_tracked(
    program: &str,
    args: &[&str],
    cfg: &PacmanTrackCfg<'_>,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(f64, String),
    on_stats: &mut dyn FnMut(InstallStats),
) -> Result<(), String> {
    let pkg_cache_dir = cfg.pkg_cache_dir;
    let pacman_log_path = cfg.pacman_log_path;
    let min_total = cfg.min_total;
    let base_progress = cfg.base_progress;
    let span_progress = cfg.span_progress;
    append_install_log(&format!("$ {} {}", program, args.join(" ")));
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start {}: {}", program, e))?;

    let state = Arc::new(Mutex::new(InstallStats {
        phase: "Resolving packages".to_string(),
        total_pkgs: min_total,
        ..InstallStats::default()
    }));
    let stderr_tail = Arc::new(Mutex::new(Vec::<String>::new()));

    let stdout_handle = child.stdout.take().map(|out| {
        let st = state.clone();
        let tail = stderr_tail.clone();
        thread::spawn(move || {
            let mut seen_dl = HashSet::new();
            let mut seen_in = HashSet::new();
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                append_install_log(&line);
                let low = line.to_ascii_lowercase();
                if (low.starts_with("error:") || low.contains("failed retrieving file") || low.contains("failed to commit transaction") || low.contains("invalid or corrupted"))
                    && let Ok(mut t) = tail.lock()
                {
                    if t.len() >= 20 {
                        t.remove(0);
                    }
                    let clean = line.trim().to_string();
                    if !clean.is_empty() {
                        t.push(clean);
                    }
                }
                if let Some(total) = parse_pacman_total_pkgs(&line)
                    && let Ok(mut guard) = st.lock()
                    && total > guard.total_pkgs
                {
                    guard.total_pkgs = total;
                }
                if let Some((kind, item)) = parse_pacman_progress_line(&line)
                    && let Ok(mut guard) = st.lock()
                {
                    match kind {
                        "downloading" => {
                            guard.phase = "Downloading packages".to_string();
                            guard.current_item = item.clone();
                            if seen_dl.insert(item) {
                                guard.downloaded_pkgs = guard.downloaded_pkgs.max(seen_dl.len());
                            }
                        }
                        "installing" => {
                            guard.phase = "Installing packages".to_string();
                            guard.current_item = item.clone();
                            if seen_in.insert(item) {
                                guard.installed_pkgs = guard.installed_pkgs.max(seen_in.len());
                            }
                        }
                        "verifying" => {
                            guard.phase = "Checking packages".to_string();
                            guard.current_item = item;
                        }
                        "hooks" => {
                            guard.phase = "Running system hooks".to_string();
                            guard.current_item = item;
                        }
                        _ => {}
                    }
                }
            }
        })
    });

    let stderr_handle = child.stderr.take().map(|err| {
        let tail = stderr_tail.clone();
        let st = state.clone();
        thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                append_install_log(&format!("[err] {}", line));
                if let Some((kind, item)) = parse_pacman_progress_line(&line)
                    && let Ok(mut guard) = st.lock()
                    && kind == "downloading"
                {
                    guard.phase = "Downloading packages".to_string();
                    guard.current_item = item;
                }
                if let Ok(mut t) = tail.lock() {
                    if t.len() >= 40 {
                        t.remove(0);
                    }
                    let clean = line.trim().to_string();
                    if !clean.is_empty() {
                        t.push(clean);
                    }
                }
            }
        })
    });

    let mut prev_bytes = dir_bytes_and_pkgs(pkg_cache_dir).0;
    let mut prev_time = Instant::now();
    let mut smoothed_bps = 0f64;
    let base_installed = count_installed_pacman_log(pacman_log_path).0;

    let status = loop {
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            if let Some(h) = stdout_handle {
                let _ = h.join();
            }
            if let Some(h) = stderr_handle {
                let _ = h.join();
            }
            return Err("Installation cancelled by user".to_string());
        }
        let (cur_bytes, cur_dl_pkgs, latest_pkg) = dir_bytes_and_pkgs(pkg_cache_dir);
        let (total_log_inst, last_inst_pkg) = count_installed_pacman_log(pacman_log_path);
        let cur_inst = total_log_inst.saturating_sub(base_installed);
        let now = Instant::now();
        let dt = now.duration_since(prev_time).as_secs_f64();
        if dt >= 0.25 {
            let delta = cur_bytes.saturating_sub(prev_bytes) as f64;
            let inst_bps = delta / dt;
            if smoothed_bps <= 0.0 {
                smoothed_bps = inst_bps;
            } else {
                smoothed_bps = smoothed_bps * 0.5 + inst_bps * 0.5;
            }
            prev_bytes = cur_bytes;
            prev_time = now;
        }
        if let Ok(mut guard) = state.lock() {
            guard.downloaded_bytes = cur_bytes;
            guard.speed_bps = if smoothed_bps >= 512.0 {
                smoothed_bps as u64
            } else {
                0
            };
            if cur_dl_pkgs > guard.downloaded_pkgs {
                guard.downloaded_pkgs = cur_dl_pkgs;
            }
            if guard.phase == "Downloading packages" && !latest_pkg.is_empty() {
                guard.current_item = latest_pkg;
            }
            if cur_inst > guard.installed_pkgs {
                guard.installed_pkgs = cur_inst;
                if !last_inst_pkg.is_empty() && guard.phase != "Running system hooks" {
                    guard.phase = "Installing packages".to_string();
                    guard.current_item = last_inst_pkg;
                }
            }
            let max_seen = guard.downloaded_pkgs.max(guard.installed_pkgs);
            if max_seen > guard.total_pkgs {
                guard.total_pkgs = max_seen;
            }
            let denom = guard.total_pkgs.max(1) as f64;
            let dl_frac = (guard.downloaded_pkgs as f64 / denom).clamp(0.0, 1.0);
            let in_frac = (guard.installed_pkgs as f64 / denom).clamp(0.0, 1.0);
            let frac = dl_frac * 0.45 + in_frac * 0.55;
            let snap = guard.clone();
            drop(guard);
            on_stats(snap.clone());
            progress(base_progress + span_progress * frac, snap.phase);
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => thread::sleep(Duration::from_millis(80)),
            Err(e) => {
                if let Some(h) = stdout_handle {
                    let _ = h.join();
                }
                if let Some(h) = stderr_handle {
                    let _ = h.join();
                }
                return Err(format!("Failed waiting for {}: {}", program, e));
            }
        }
    };

    if let Some(h) = stdout_handle {
        let _ = h.join();
    }
    if let Some(h) = stderr_handle {
        let _ = h.join();
    }
    if !status.success() {
        let reason = stderr_tail
            .lock()
            .ok()
            .map(|t| {
                let useful: Vec<String> = t
                    .iter()
                    .filter(|l| {
                        let low = l.to_ascii_lowercase();
                        !low.contains("failed to install packages to new root")
                    })
                    .cloned()
                    .collect();
                if let Some(err_line) = useful.iter().rev().find(|l| {
                    let low = l.to_ascii_lowercase();
                    low.starts_with("error:")
                        || low.contains("error:")
                        || low.contains("failed retrieving")
                        || low.contains("corrupted")
                        || low.contains("conflict")
                }) {
                    err_line.clone()
                } else if !useful.is_empty() {
                    useful.into_iter().rev().take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | ")
                } else {
                    t.last().cloned().unwrap_or_default()
                }
            })
            .unwrap_or_default();
        if reason.is_empty() {
            return Err(format!(
                "{} failed ({}). See {}",
                program, status, INSTALL_LOG_PATH
            ));
        }
        return Err(format!("{} failed: {} (log: {})", program, reason, INSTALL_LOG_PATH));
    }
    Ok(())
}

fn chroot_cmd(script: &str) -> Result<(), String> {
    append_install_log(&format!("$ arch-chroot {} sh -c <script>", MOUNT_ROOT));
    let out = Command::new("arch-chroot")
        .args([MOUNT_ROOT, "sh", "-c", script])
        .output()
        .map_err(|e| format!("Failed to execute arch-chroot: {}", e))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !stdout.trim().is_empty() {
        append_install_log(stdout.trim());
    }
    if !stderr.trim().is_empty() {
        append_install_log(&format!("[err] {}", stderr.trim()));
    }
    if !out.status.success() {
        let detail = if stderr.trim().is_empty() {
            stdout.lines().last().unwrap_or("").trim()
        } else {
            stderr.lines().last().unwrap_or("").trim()
        };
        return Err(format!(
            "Configuration step failed ({}): {}",
            out.status, detail
        ));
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
    let raw = fs::read_to_string(&conf_path).map_err(|e| {
        format!(
            "Failed to read {} (is mkinitcpio installed?): {}",
            conf_path.display(),
            e
        )
    })?;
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

fn write_desktop_configs(
    config: &InstallConfig,
    plan: &DesktopSelectionPlan,
) -> Result<(), String> {
    let lang = UiLang::from_code(&config.lang_code);
    let has_gui = config.desktop_ids.iter().any(|id| id != "minimal-tty");
    let apply_dark_gtk = plan.has_minimal_wm && !plan.has_full_de;
    if has_gui {
        if plan.needs_shared_keyring {
            write_target(
                "/etc/xdg/xdg-desktop-portal/portals.conf",
                "[preferred]\ndefault=gtk\norg.freedesktop.impl.portal.Secret=gnome-keyring\n",
            )?;
            write_target(
                "/etc/xdg/xdg-desktop-portal/hyprland-portals.conf",
                "[preferred]\ndefault=hyprland;gtk\norg.freedesktop.impl.portal.Secret=gnome-keyring\n",
            )?;
            for name in [
                "sway-portals.conf",
                "labwc-portals.conf",
                "niri-portals.conf",
                "river-portals.conf",
                "wayfire-portals.conf",
                "wlroots-portals.conf",
            ] {
                write_target(
                    &format!("/etc/xdg/xdg-desktop-portal/{}", name),
                    "[preferred]\ndefault=wlr;gtk\norg.freedesktop.impl.portal.Secret=gnome-keyring\n",
                )?;
            }
            write_target(
                "/etc/xdg/xdg-desktop-portal/kde-portals.conf",
                "[preferred]\ndefault=kde;gtk\norg.freedesktop.impl.portal.Secret=gnome-keyring\n",
            )?;
            write_target(
                "/etc/xdg/xdg-desktop-portal/gnome-portals.conf",
                "[preferred]\ndefault=gnome;gtk\norg.freedesktop.impl.portal.Secret=gnome-keyring\n",
            )?;
            write_target(
                "/etc/skel/.config/kwalletrc",
                "[org.freedesktop.secrets]\napiEnabled=false\n",
            )?;
            for flag_file in [
                "chromium-flags.conf",
                "chrome-flags.conf",
                "brave-flags.conf",
                "vivaldi-flags.conf",
                "opera-flags.conf",
                "electron-flags.conf",
            ] {
                write_target(
                    &format!("/etc/skel/.config/{}", flag_file),
                    generate_browser_flags(),
                )?;
            }
        }
        write_target(
            "/etc/profile.d/kyokai-browser.sh",
            "export XDG_CONFIG_HOME=\"${XDG_CONFIG_HOME:-$HOME/.config}\"\nexport XDG_CACHE_HOME=\"${XDG_CACHE_HOME:-$HOME/.cache}\"\nexport XDG_DATA_HOME=\"${XDG_DATA_HOME:-$HOME/.local/share}\"\nexport ELECTRON_OZONE_PLATFORM_HINT=auto\n",
        )?;
        write_target(
            "/usr/local/bin/kyokai-browser",
            generate_browser_launcher_script(),
        )?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let bpath = Path::new(MOUNT_ROOT).join("usr/local/bin/kyokai-browser");
            if let Ok(meta) = fs::metadata(&bpath) {
                let mut perms = meta.permissions();
                perms.set_mode(0o755);
                let _ = fs::set_permissions(&bpath, perms);
            }
        }
        if apply_dark_gtk {
            write_target("/etc/skel/.config/gtk-3.0/settings.ini", generate_gtk_settings())?;
            write_target("/etc/skel/.config/gtk-4.0/settings.ini", generate_gtk_settings())?;
            write_target("/etc/skel/.config/gtk-3.0/gtk.css", generate_gtk_css())?;
            write_target("/etc/skel/.config/gtk-4.0/gtk.css", generate_gtk_css())?;
        }
        if plan.wayland_launcher.is_some() {
            write_target("/etc/skel/.config/mako/config", generate_mako_config())?;
        }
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

    if plan.wayland_launcher == Some("fuzzel") {
        write_target(
            "/etc/skel/.config/fuzzel/fuzzel.ini",
            generate_fuzzel_config(),
        )?;
    }

    if config.desktop_ids.iter().any(|id| id == "labwc") {
        write_target(
            "/etc/skel/.config/labwc/rc.xml",
            &generate_labwc_rc(plan.wayland_terminal, plan.wayland_fm, plan.wayland_launcher),
        )?;
        write_target(
            "/etc/skel/.config/labwc/menu.xml",
            &generate_labwc_menu(plan.wayland_terminal),
        )?;
        write_target(
            "/etc/skel/.config/labwc/themerc-override",
            generate_labwc_themerc(),
        )?;
        write_target(
            "/etc/skel/.config/labwc/environment",
            &generate_labwc_environment(lang, apply_dark_gtk),
        )?;
        write_target(
            "/etc/skel/.config/labwc/autostart",
            &generate_labwc_autostart(plan.has_polkit_gnome, apply_dark_gtk),
        )?;
        write_target(
            "/etc/skel/.config/labwc/waybar.jsonc",
            &generate_labwc_waybar_jsonc(plan.wayland_launcher.unwrap_or("fuzzel")),
        )?;
        write_target(
            "/etc/skel/.config/labwc/waybar.css",
            generate_waybar_css(),
        )?;
    }

    if config.desktop_ids.iter().any(|id| id == "sway") {
        write_target(
            "/etc/skel/.config/sway/config",
            &generate_sway_config(
                plan.wayland_terminal,
                plan.wayland_fm,
                plan.wayland_launcher.unwrap_or("fuzzel"),
                plan.has_polkit_gnome,
                lang,
            ),
        )?;
    }

    if config.desktop_ids.iter().any(|id| id == "hyprland") {
        write_target(
            "/etc/skel/.config/hypr/hyprland.lua",
            &generate_hyprland_lua(
                plan.wayland_terminal,
                plan.wayland_fm,
                plan.wayland_launcher.unwrap_or("fuzzel"),
                plan.has_polkit_gnome,
                apply_dark_gtk,
                lang,
            ),
        )?;
        write_target(
            "/etc/skel/.config/hypr/waybar.jsonc",
            generate_hypr_waybar_jsonc(),
        )?;
        write_target(
            "/etc/skel/.config/hypr/waybar.css",
            generate_waybar_css(),
        )?;
    }

    if config.desktop_ids.iter().any(|id| id == "niri") {
        write_target(
            "/etc/skel/.config/niri/config.kdl",
            &generate_niri_config(
                plan.wayland_terminal,
                plan.wayland_fm,
                plan.wayland_launcher.unwrap_or("fuzzel"),
                plan.has_polkit_gnome,
                lang,
            ),
        )?;
    }

    if config.desktop_ids.iter().any(|id| id == "i3") {
        write_target(
            "/etc/skel/.config/i3/config",
            &generate_i3_config(
                plan.x11_terminal,
                plan.wayland_fm,
                plan.x11_launcher.unwrap_or("rofi"),
                plan.has_polkit_gnome,
                lang,
            ),
        )?;
    }

    Ok(())
}

fn pam_gnome_keyring_script() -> &'static str {
    "for pf in /etc/pam.d/login /etc/pam.d/greetd /etc/pam.d/sddm /etc/pam.d/lightdm /etc/pam.d/ly /etc/pam.d/gdm-password /etc/pam.d/cosmic-greeter; do\n\
  [ -f \"$pf\" ] || continue\n\
  grep -q 'pam_gnome_keyring.so' \"$pf\" && continue\n\
  awk 'BEGIN{a=0} /^auth[[:space:]]/ {last=NR} {lines[NR]=$0} END{\n\
    for(i=1;i<=NR;i++){\n\
      print lines[i];\n\
      if(i==last){print \"auth       optional     pam_gnome_keyring.so\"; a=1}\n\
    }\n\
    if(a==0){print \"auth       optional     pam_gnome_keyring.so\"}\n\
    print \"session    optional     pam_gnome_keyring.so auto_start\"\n\
  }' \"$pf\" > \"${pf}.kyokai-tmp\" && mv \"${pf}.kyokai-tmp\" \"$pf\"\n\
done\n"
}

#[allow(clippy::too_many_arguments)]
pub fn run_install(
    config: &InstallConfig,
    probe: &SystemProbe,
    dry_run: bool,
    cancel: Arc<AtomicBool>,
    rollback: &mut RollbackStack,
    progress: &mut dyn FnMut(f64, String),
    step: &mut dyn FnMut(String),
    on_stats: &mut dyn FnMut(InstallStats),
) -> Result<(), String> {
    if !dry_run {
        let _ = fs::write(INSTALL_LOG_PATH, "");
    }
    let target = config
        .target
        .as_ref()
        .ok_or_else(|| "No target selected".to_string())?;
    let disk_info = probe.disks.iter().find(|d| d.path == target.disk_path());
    let disk_pt_type = disk_info.map(|d| d.pt_type.as_str()).unwrap_or("gpt");
    let sector_size = disk_info.map(|d| d.sector_size).unwrap_or(512);
    let install_lang = UiLang::from_code(&config.lang_code);
    let plan = resolve_desktop_plan(&config.desktop_ids);
    let chosen_dm = plan.display_manager;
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
    for p in firmware_packages(config.gpu) {
        if !pkgs.contains(&p) {
            pkgs.push(p);
        }
    }
    if has_gui && matches!(install_lang, UiLang::Ja | UiLang::Zh) && !pkgs.contains(&"wqy-microhei") {
        pkgs.push("wqy-microhei");
    }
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
    for p in &plan.packages {
        if !pkgs.contains(p) {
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

    progress(0.05, "Preparing disk".to_string());
    step("Preparing partitions and Btrfs layout".to_string());
    check_cancel(&cancel)?;
    let mut file_log = |msg: String| {
        if !dry_run {
            append_install_log(&msg);
        }
    };
    let storage = prepare_storage(config, disk_pt_type, sector_size, rollback, dry_run, &mut file_log)?;
    if !dry_run {
        append_install_log(&format!(
            "Prepared root={} boot={} (partuuid={}) net={}",
            storage.root_partition,
            storage.boot_partition,
            storage.boot_partuuid,
            config.network_stack.label()
        ));
    }
    check_cancel(&cancel)?;
    step("Disk ready".to_string());

    progress(0.12, "Selecting mirror".to_string());
    step("Selecting fastest mirror".to_string());
    let mut ranked_mirrorlist = String::new();
    if dry_run {
        if let Some(m) = &config.selected_mirror_url {
            step(format!("Mirror: {}", m));
        } else {
            step("Mirror: auto".to_string());
        }
    } else if let Some(preferred) = &config.selected_mirror_url {
        let mut list = vec![kyokai_installer::RankedMirror {
            url: preferred.clone(),
            speed_bps: 0,
            latency_ms: config.selected_mirror_latency_ms.unwrap_or(0),
        }];
        for fallback in kyokai_installer::DEFAULT_MIRRORS.iter().take(5) {
            if *fallback != preferred {
                list.push(kyokai_installer::RankedMirror {
                    url: (*fallback).to_string(),
                    speed_bps: 0,
                    latency_ms: 0,
                });
            }
        }
        list.truncate(5);
        ranked_mirrorlist = crate::mirror::render_mirrorlist(&list);
        let _ = fs::write("/etc/pacman.d/mirrorlist", &ranked_mirrorlist);
        append_install_log(&format!("Selected mirror: {}", preferred));
    } else {
        let candidates = crate::mirror::collect_candidates();
        let top = crate::mirror::rank_mirrors(&candidates, 5);
        if !top.is_empty() {
            ranked_mirrorlist = crate::mirror::render_mirrorlist(&top);
            let _ = fs::write("/etc/pacman.d/mirrorlist", &ranked_mirrorlist);
            append_install_log(&format!(
                "Top mirror: {} ({})",
                top[0].url,
                format_latency(top[0].latency_ms)
            ));
        }
    }

    check_cancel(&cancel)?;
    progress(0.18, "Installing packages".to_string());
    step(format!("Installing base and selected packages ({})", stage1_pkgs.len()));
    let pkg_cache = Path::new(MOUNT_ROOT).join("var/cache/pacman/pkg");
    let pacman_log = Path::new(MOUNT_ROOT).join("var/log/pacman.log");
    if dry_run {
        on_stats(InstallStats {
            phase: "Downloading packages".to_string(),
            current_item: "linux".to_string(),
            downloaded_pkgs: stage1_pkgs.len() / 2,
            installed_pkgs: stage1_pkgs.len() / 3,
            total_pkgs: stage1_pkgs.len(),
            downloaded_bytes: 128 * 1024 * 1024,
            speed_bps: 12 * 1024 * 1024,
        });
        thread::sleep(Duration::from_millis(250));
    } else if use_multilib {
        let tmp_conf = "/tmp/kyokai-pacman.conf";
        fs::write(tmp_conf, generate_pacman_conf(false, true))
            .map_err(|e| format!("Failed to write {}: {}", tmp_conf, e))?;
        let mut args = vec!["-K", "-C", tmp_conf, MOUNT_ROOT];
        args.extend(stage1_pkgs.iter().copied());
        let res = run_pacman_tracked(
            "pacstrap",
            &args,
            &PacmanTrackCfg {
                pkg_cache_dir: &pkg_cache,
                pacman_log_path: &pacman_log,
                min_total: stage1_pkgs.len(),
                base_progress: 0.18,
                span_progress: 0.44,
            },
            &cancel,
            progress,
            on_stats,
        );
        let _ = fs::remove_file(tmp_conf);
        res?;
    } else {
        let mut args = vec!["-K", MOUNT_ROOT];
        args.extend(stage1_pkgs.iter().copied());
        run_pacman_tracked(
            "pacstrap",
            &args,
            &PacmanTrackCfg {
                pkg_cache_dir: &pkg_cache,
                pacman_log_path: &pacman_log,
                min_total: stage1_pkgs.len(),
                base_progress: 0.18,
                span_progress: 0.44,
            },
            &cancel,
            progress,
            on_stats,
        )?;
    }

    check_cancel(&cancel)?;
    progress(0.64, "Writing system config".to_string());
    step("Applying system and desktop configs".to_string());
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
        thread::sleep(Duration::from_millis(200));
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
        write_target("/etc/locale.gen", locale_gen_for(install_lang))?;
        write_target("/etc/locale.conf", locale_conf_for(install_lang))?;
        write_target("/etc/vconsole.conf", vconsole_conf_for(install_lang))?;
        write_target("/usr/share/kyokai/os-release", TPL_OS_RELEASE)?;
        write_target("/usr/share/kyokai/lsb-release", TPL_LSB_RELEASE)?;
        write_target("/usr/share/kyokai/issue", TPL_ISSUE)?;
        write_target("/usr/lib/os-release", TPL_OS_RELEASE)?;
        write_target("/etc/lsb-release", TPL_LSB_RELEASE)?;
        write_target("/etc/issue", TPL_ISSUE)?;
        write_target("/etc/motd", "KyokaiLinux :: run kyokai-doctor\n")?;
        write_target(
            "/etc/pacman.conf",
            &generate_pacman_conf(use_cachyos, use_multilib),
        )?;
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
            patch_nftables_storage_rule(TPL_NFTABLES_CONF, true)
                .unwrap_or_else(|| TPL_NFTABLES_CONF.to_string())
        } else {
            TPL_NFTABLES_CONF.to_string()
        };
        write_target("/etc/nftables.conf", &nft_conf)?;
        write_target("/etc/default/earlyoom", TPL_EARLYOOM_CONF)?;
        write_target("/etc/systemd/system.conf.d/00-kyokai.conf", TPL_SYSTEM_CONF)?;
        write_target(
            "/etc/systemd/coredump.conf.d/00-kyokai.conf",
            TPL_COREDUMP_CONF,
        )?;
        write_target("/etc/systemd/logind.conf.d/00-kyokai.conf", TPL_LOGIND_CONF)?;
        write_target("/etc/tmpfiles.d/kyokai.conf", TPL_TMPFILES_CONF)?;
        write_target("/etc/udev/rules.d/60-kyokai-io.rules", TPL_IO_UDEV_RULES)?;
        write_target("/etc/systemd/zram-generator.conf", TPL_ZRAM_CONF)?;
        write_target(
            "/etc/systemd/journald.conf.d/00-kyokai.conf",
            TPL_JOURNALD_CONF,
        )?;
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
            concat!(
                "[[ $- != *i* ]] && return\n",
                "alias ls='ls --color=auto'\n",
                "alias grep='grep --color=auto'\n",
                "PS1='[\\u@\\h \\W]\\$ '\n",
                "export PATH=\"$HOME/.local/bin:$PATH\"\n",
                "alias clean='sudo kyokai-clean'\n",
                "alias snap='sudo kyokai-ctl snapshot-list'\n",
                "[ -r /etc/profile.d/kyokai-fastfetch.sh ] && . /etc/profile.d/kyokai-fastfetch.sh\n",
                "if [ -t 1 ] && [ -x /usr/local/bin/kyokai-welcome ]; then\n",
                "    /usr/local/bin/kyokai-welcome --once\n",
                "fi\n"
            ),
        )?;
        write_target(
            "/etc/profile.d/kyokai-welcome.sh",
            "case \"$-\" in\n    *i*)\n        if [ \"$(id -u)\" -ne 0 ] && [ -x /usr/local/bin/kyokai-welcome ]; then\n            /usr/local/bin/kyokai-welcome --once\n        fi\n        ;;\nesac\n",
        )?;
        write_target(
            "/etc/xdg/autostart/kyokai-welcome.desktop",
            "[Desktop Entry]\nType=Application\nName=KyokaiLinux Welcome\nExec=/usr/local/bin/kyokai-ctl welcome-desktop\nTerminal=false\nNoDisplay=true\n",
        )?;
        write_target(
            "/etc/pacman.d/hooks/80-kyokai-bootspace.hook",
            TPL_BOOTSPACE_HOOK,
        )?;
        write_target("/etc/pacman.d/hooks/99-kyokai-limine.hook", TPL_LIMINE_HOOK)?;
        write_target(
            "/etc/pacman.d/hooks/95-kyokai-paccache.hook",
            TPL_PACCACHE_HOOK,
        )?;
        write_target(
            "/etc/pacman.d/hooks/96-kyokai-os-release.hook",
            TPL_OS_RELEASE_HOOK,
        )?;
        write_desktop_configs(config, &plan)?;
        write_target(
            "/etc/systemd/system/kyokai-storage.service",
            &format!(
                "[Unit]\nDescription=KyokaiLinux local Wi-Fi storage\nAfter=network-online.target\n\n[Service]\nType=simple\nUser={user}\nExecStart=/usr/local/bin/kyokai-storage serve --dir /srv/kyokai-storage --port 8090\nRestart=on-failure\nNoNewPrivileges=yes\nPrivateTmp=yes\nProtectSystem=strict\nReadWritePaths=/srv/kyokai-storage\n\n[Install]\nWantedBy=multi-user.target\n",
                user = config.username.trim()
            ),
        )?;
        write_target(
            "/etc/systemd/system/kyokai-btrfs-scrub.service",
            TPL_SCRUB_SVC,
        )?;
        write_target("/etc/systemd/system/kyokai-btrfs-scrub.timer", TPL_SCRUB_TMR)?;
        write_target(
            "/etc/systemd/system/kyokai-btrfs-balance.service",
            TPL_BAL_SVC,
        )?;
        write_target(
            "/etc/systemd/system/kyokai-btrfs-balance.timer",
            TPL_BAL_TMR,
        )?;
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
        if chosen_dm == Some("greetd") {
            write_target(
                "/etc/greetd/config.toml",
                &generate_greetd_config(plan.greetd_cmd),
            )?;
            if vconsole_conf_for(install_lang).contains("FONT=") {
                write_target(
                    "/etc/systemd/system/greetd.service.d/10-kyokai-font.conf",
                    "[Unit]\nWants=systemd-vconsole-setup.service\nAfter=systemd-vconsole-setup.service\n",
                )?;
            }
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
    progress(0.74, "Configuring user and services".to_string());
    step("Creating user, initramfs, and services".to_string());
    if dry_run {
        thread::sleep(Duration::from_millis(200));
    } else {
        if use_cachyos && !cachyos_pkgs.is_empty() {
            step("Installing CachyOS kernel packages".to_string());
            let key_script = concat!(
                "KEY_OK=0\n",
                "for ks in keyserver.ubuntu.com hkps://keyserver.ubuntu.com:443 keys.openpgp.org keyserver.pgp.com; do\n",
                "  if pacman-key --recv-keys F3B607488DB35A47 --keyserver \"$ks\"; then\n",
                "    KEY_OK=1\n",
                "    break\n",
                "  fi\n",
                "done\n",
                "if [ \"$KEY_OK\" -eq 0 ] && command -v curl >/dev/null 2>&1; then\n",
                "  if curl -fsSL --max-time 15 \"https://keyserver.ubuntu.com/pks/lookup?op=get&search=0xF3B607488DB35A47\" -o /tmp/cachyos.asc; then\n",
                "    if pacman-key --add /tmp/cachyos.asc && pacman-key --finger F3B607488DB35A47 >/dev/null 2>&1; then\n",
                "      KEY_OK=1\n",
                "    fi\n",
                "    rm -f /tmp/cachyos.asc\n",
                "  fi\n",
                "fi\n",
                "[ \"$KEY_OK\" -eq 1 ] || exit 1\n",
                "pacman-key --lsign-key F3B607488DB35A47\n"
            );
            chroot_cmd(key_script)?;
            let mut cargs = vec![MOUNT_ROOT, "pacman", "-Syu", "--noconfirm"];
            cargs.extend(cachyos_pkgs.iter().copied());
            run_pacman_tracked(
                "arch-chroot",
                &cargs,
                &PacmanTrackCfg {
                    pkg_cache_dir: &pkg_cache,
                    pacman_log_path: &pacman_log,
                    min_total: cachyos_pkgs.len(),
                    base_progress: 0.74,
                    span_progress: 0.08,
                },
                &cancel,
                progress,
                on_stats,
            )?;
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
/usr/local/bin/kyokai-ctl limine-sync\n\
KYOKAI_GROUPS=\"wheel,audio,video,input,storage\"\n\
getent group network >/dev/null 2>&1 && KYOKAI_GROUPS=\"$KYOKAI_GROUPS,network\"\n\
useradd -m -G \"$KYOKAI_GROUPS\" -s /bin/bash {user}\n\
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
mkdir -p /srv/kyokai-storage\n\
chown {user}:{user} /srv/kyokai-storage\n",
            tz = config.timezone,
            user = config.username.trim(),
            net_script = net_script,
        );
        if has_gui {
            chroot_script.push_str(
                "systemctl --global enable pipewire.service pipewire-pulse.service wireplumber.service\n",
            );
            if plan.needs_shared_keyring {
                chroot_script.push_str(pam_gnome_keyring_script());
            }
            chroot_script.push_str(&format!(
                "su - {user} -c 'xdg-user-dirs-update' 2>/dev/null || true\n",
                user = config.username.trim()
            ));
        }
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
                "ln -sfn /srv/kyokai-storage /home/{u}/Storage\nchown -h {u}:{u} /home/{u}/Storage\nsystemctl enable kyokai-storage.service\n",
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
        chroot_cmd(&chroot_script)?;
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
    progress(0.90, "Installing bootloader".to_string());
    step(format!("Installing Limine ({})", config.firmware.label()));
    if dry_run {
        thread::sleep(Duration::from_millis(200));
    } else {
        install_limine(config, &storage, step)?;
    }

    check_cancel(&cancel)?;
    progress(0.96, "Finalizing".to_string());
    step("Finishing and flushing disk".to_string());
    if !dry_run {
        let log_dst = Path::new(MOUNT_ROOT).join("var/log/kyokai-install.log");
        let _ = fs::copy(INSTALL_LOG_PATH, log_dst);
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
            let msg = format!("Warning: unmount failed: {}", umount_errs.join(", "));
            append_install_log(&msg);
            step(msg);
        }
    }
    rollback.clear_committed();
    on_stats(InstallStats {
        phase: "Complete".to_string(),
        current_item: OS_NAME.to_string(),
        downloaded_pkgs: stage1_pkgs.len(),
        installed_pkgs: stage1_pkgs.len(),
        total_pkgs: stage1_pkgs.len(),
        downloaded_bytes: 0,
        speed_bps: 0,
    });
    progress(1.0, "Complete".to_string());
    step("KyokaiLinux is installed".to_string());
    Ok(())
}

fn install_limine(
    config: &InstallConfig,
    storage: &PreparedStorage,
    step: &mut dyn FnMut(String),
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
        append_install_log(&format!(
            "Registering UEFI entry for {} on {} part {}",
            OS_NAME, storage.disk_path, part_str
        ));
        match Command::new("efibootmgr")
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
            .output()
        {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                let err_txt = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let warn = format!(
                    "Warning: efibootmgr failed ({}): {}",
                    out.status,
                    if err_txt.is_empty() { "unknown error" } else { &err_txt }
                );
                append_install_log(&warn);
                step(warn);
            }
            Err(e) => {
                let warn = format!("Warning: efibootmgr could not run: {}", e);
                append_install_log(&warn);
                step(warn);
            }
        }
    } else {
        let boot_limine = Path::new(MOUNT_ROOT).join("boot/limine");
        fs::create_dir_all(&boot_limine)
            .map_err(|e| format!("Failed to create /boot/limine: {}", e))?;
        fs::copy(&limine_sys_src, boot_limine.join("limine-bios.sys"))
            .map_err(|e| format!("Failed to copy limine-bios.sys: {}", e))?;
        append_install_log(&format!("$ limine bios-install {}", storage.disk_path));
        let out = Command::new("limine")
            .args(["bios-install", &storage.disk_path])
            .output()
            .map_err(|e| format!("Failed to run limine bios-install: {}", e))?;
        if !out.status.success() {
            return Err(format!(
                "limine bios-install failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    }
    Ok(())
}
