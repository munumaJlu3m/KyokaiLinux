use crate::catalog::{base_packages, gaming_packages, gpu_packages, resolve_desktop_selection};
use crate::disk::{BTRFS_OPTS, MOUNT_ROOT, PreparedStorage, RollbackStack, prepare_storage};
use crate::model::{
    FirmwareMode, GpuChoice, InstallConfig, KernelChoice, NetworkStack, OS_ID, OS_NAME,
    SystemProbe,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootMeta {
    pub kernel_vmlinuz: String,
    pub kernel_initramfs: String,
    pub root_uuid: String,
    pub cpu_ucode: Option<String>,
    pub extra_cmdline: String,
    pub windows_esp_partuuid: Option<String>,
    pub timeout_secs: u32,
    pub enable_snapper: bool,
}

pub fn generate_fstab(storage: &PreparedStorage, enable_snapper: bool, total_ram_mib: u64) -> String {
    let tmp_mib = (total_ram_mib / 4).clamp(1024, 4096);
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

pub fn generate_limine_conf(meta: &BootMeta) -> String {
    let mut out = String::new();
    out.push_str(&format!("timeout: {}\n", meta.timeout_secs));
    out.push_str("verbose: no\n");
    out.push_str("remember_last_entry: yes\n");
    out.push_str("interface_branding: KyokaiLinux\n");
    out.push_str("interface_branding_colour: e5e5e5\n");
    out.push_str("interface_help_hidden: yes\n");
    out.push_str("interface_help_colour: 888888\n");
    out.push_str("term_palette: 000000;cccccc;cccccc;cccccc;666666;aaaaaa;bbbbbb;e5e5e5\n");
    out.push_str("term_palette_bright: 888888;ffffff;e5e5e5;e5e5e5;999999;cccccc;dddddd;ffffff\n");
    out.push_str("term_background: 000000\n");
    out.push_str("term_foreground: e5e5e5\n");
    out.push_str("\n");
    let mut cmdline = format!(
        "root=UUID={} rootflags=subvol=@,{} rw quiet loglevel=3",
        meta.root_uuid, BTRFS_OPTS
    );
    if !meta.extra_cmdline.trim().is_empty() {
        cmdline.push(' ');
        cmdline.push_str(meta.extra_cmdline.trim());
    }
    out.push_str(&format!("/{}\n", OS_NAME));
    out.push_str("    protocol: linux\n");
    out.push_str(&format!("    path: boot():/{}\n", meta.kernel_vmlinuz));
    if let Some(ucode) = &meta.cpu_ucode {
        out.push_str(&format!("    module_path: boot():/{}\n", ucode));
    }
    out.push_str(&format!("    module_path: boot():/{}\n", meta.kernel_initramfs));
    out.push_str(&format!("    cmdline: {}\n", cmdline));
    out.push_str(&format!("\n/{} (recovery)\n", OS_NAME));
    out.push_str("    protocol: linux\n");
    out.push_str(&format!("    path: boot():/{}\n", meta.kernel_vmlinuz));
    if let Some(ucode) = &meta.cpu_ucode {
        out.push_str(&format!("    module_path: boot():/{}\n", ucode));
    }
    out.push_str(&format!("    module_path: boot():/{}\n", meta.kernel_initramfs));
    out.push_str(&format!(
        "    cmdline: root=UUID={} rootflags=subvol=@,{} rw systemd.unit=rescue.target\n",
        meta.root_uuid, BTRFS_OPTS
    ));
    if let Some(win_partuuid) = &meta.windows_esp_partuuid {
        out.push_str("\n/Windows\n");
        out.push_str("    protocol: efi_chainload\n");
        out.push_str(&format!(
            "    image_path: uuid({}):/EFI/Microsoft/Boot/bootmgfw.efi\n",
            win_partuuid
        ));
    }
    out
}

pub fn generate_os_release() -> String {
    format!(
        "NAME=\"{}\"\nPRETTY_NAME=\"{}\"\nID={}\nID_LIKE=arch\nBUILD_ID=rolling\nANSI_COLOR=\"0;37\"\nHOME_URL=\"https://github.com/munumaJlu3m/KyokaiLinux\"\nSUPPORT_URL=\"https://github.com/munumaJlu3m/KyokaiLinux/issues\"\nBUG_REPORT_URL=\"https://github.com/munumaJlu3m/KyokaiLinux/issues\"\nLOGO=kyokai\n",
        OS_NAME, OS_NAME, OS_ID
    )
}

pub fn generate_lsb_release() -> String {
    format!(
        "DISTRIB_ID={}\nDISTRIB_RELEASE=rolling\nDISTRIB_DESCRIPTION=\"{}\"\n",
        OS_ID, OS_NAME
    )
}

pub fn generate_fastfetch_logo() -> &'static str {
    "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠹⣿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⡟⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢹⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⡿⠀⠀⠀⠀⠀⠀⠀⠀⢰⣖⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⠇⠀⠀⠀⠀⠀⡀⠀⠀⣞⣿⢐⠄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⠀⠀⠀⠀⠀⢀⡆⢀⠸⠷⣿⣵⣃⣀⣀⡧⡼⠀⠀⠀⡆⠀⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⠄⠀⠀⠀⢠⣠⣴⣶⣶⡾⣾⣿⣿⣿⣿⣿⣷⣿⣾⣶⣮⣤⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⡇⠀⠀⠈⣿⡽⢋⠁⠁⣩⣷⣿⣿⣿⣿⣿⣷⣉⠉⠉⡻⢿⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣧⠀⢦⢆⡿⣷⣿⣆⣢⣼⣿⣿⣿⣿⣿⣿⣿⣷⣠⣰⣿⣾⠀⠂⡀⠀⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⣄⠈⠳⡝⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠀⠂⠀⢠⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⣿⡄⠀⠀⠹⣿⣿⣿⣿⣿⣿⣿⣽⣿⣿⣿⣿⣿⣿⣿⠏⠀⠀⢠⣿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡄⠀⠀⠘⢻⣿⣿⣿⣿⣿⣷⣿⣿⣿⣿⣿⡿⠋⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⣧⣀⣀⢀⠈⢻⠿⣿⣿⣿⣿⣿⡿⣟⠉⠀⡀⠀⠀⠀⣻⣿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⠛⢻⡻⣮⣽⡫⣯⡵⣯⣛⠿⠿⣿⡷⠀⠀⣿⣿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠏⠀⠀⠀⠘⠙⠳⠵⠻⣮⣻⣾⠟⠀⠀⠈⡗⠀⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⣿⣿⣿⠿⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠻⢿⣿⣿⣿⣿⣿⣿⣿\n⣿⣿⣿⣿⠟⠉⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠙⠻⣿⣿⣿\n⣿⣿⣿⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠘⣿⣿\n⣿⣿⡏⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢿⣿\n"
}

pub fn generate_fastfetch_config() -> &'static str {
    r#"{
  "$schema": "https://github.com/fastfetch-cli/fastfetch/raw/dev/doc/json_schema.json",
  "logo": {
    "type": "file",
    "source": "/etc/kyokai/logo.txt",
    "padding": {
      "top": 0,
      "left": 1,
      "right": 3
    },
    "color": {
      "1": "38;2;229;229;229"
    }
  },
  "display": {
    "separator": " :: ",
    "color": {
      "keys": "38;2;140;140;148",
      "title": "38;2;255;255;255",
      "separator": "38;2;96;96;104",
      "output": "38;2;229;229;229"
    }
  },
  "modules": [
    {
      "type": "custom",
      "format": ""
    },
    {
      "type": "custom",
      "format": "Kyōkai [境界]"
    },
    {
      "type": "separator",
      "string": "─"
    },
    {
      "type": "os",
      "key": "OS"
    },
    {
      "type": "kernel",
      "key": "Kernel"
    },
    {
      "type": "uptime",
      "key": "Uptime"
    },
    {
      "type": "packages",
      "key": "Packages"
    },
    {
      "type": "shell",
      "key": "Shell"
    },
    {
      "type": "terminal",
      "key": "Terminal"
    },
    {
      "type": "wm",
      "key": "WM / DE"
    },
    {
      "type": "cpu",
      "key": "CPU"
    },
    {
      "type": "gpu",
      "key": "GPU"
    },
    {
      "type": "memory",
      "key": "Memory"
    },
    {
      "type": "swap",
      "key": "Swap"
    },
    {
      "type": "disk",
      "key": "Disk",
      "folders": "/"
    },
    {
      "type": "locale",
      "key": "Locale"
    },
    {
      "type": "custom",
      "format": "────────────────────────────"
    },
    {
      "type": "custom",
      "format": "btrfs zstd:3  ·  limine"
    }
  ]
}
"#
}

pub fn generate_zram_config() -> &'static str {
    "[zram0]\nzram-size = min(ram, 8192)\ncompression-algorithm = zstd\nswap-priority = 100\nfs-type = swap\n"
}

pub fn generate_journald_config() -> &'static str {
    "[Journal]\nSystemMaxUse=128M\nRuntimeMaxUse=64M\nMaxRetentionSec=2week\nCompress=yes\n"
}

pub fn generate_sysctl_config() -> &'static str {
    "vm.swappiness = 180\nvm.watermark_boost_factor = 0\nvm.watermark_scale_factor = 125\nvm.page-cluster = 0\nvm.vfs_cache_pressure = 75\nvm.dirty_bytes = 268435456\nvm.dirty_background_bytes = 67108864\nvm.min_free_kbytes = 65536\nvm.compaction_proactiveness = 0\nkernel.nmi_watchdog = 0\nkernel.split_lock_mitigate = 0\nkernel.printk = 3 3 3 3\nfs.inotify.max_user_watches = 524288\nnet.core.default_qdisc = fq\nnet.ipv4.tcp_congestion_control = bbr\nnet.ipv4.tcp_fastopen = 3\n"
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

pub fn generate_bootspace_hook() -> &'static str {
    "[Trigger]\nOperation = Install\nOperation = Upgrade\nType = Package\nTarget = linux\nTarget = linux-zen\nTarget = linux-lts\nTarget = linux-cachyos\nTarget = linux-kyokai-gaming\n\n[Action]\nDescription = Checking free space on /boot before kernel transaction...\nWhen = PreTransaction\nExec = /usr/local/bin/kyokai-ctl check-boot\nAbortOnFail\n"
}

pub fn generate_io_udev_rules() -> &'static str {
    "ACTION==\"add|change\", KERNEL==\"nvme[0-9]*n[0-9]*\", ATTR{queue/scheduler}=\"none\"\nACTION==\"add|change\", KERNEL==\"sd[a-z]*|vd[a-z]*\", ATTR{queue/rotational}==\"0\", ATTR{queue/scheduler}=\"mq-deadline\"\nACTION==\"add|change\", KERNEL==\"sd[a-z]*\", ATTR{queue/rotational}==\"1\", ATTR{queue/scheduler}=\"bfq\"\n"
}

pub fn generate_coredump_config() -> &'static str {
    "[Coredump]\nStorage=none\nProcessSizeMax=0\n"
}

pub fn generate_tmpfiles_config() -> &'static str {
    "d /var/tmp 1777 root root 7d\n"
}

pub fn generate_snapper_config() -> &'static str {
    "SUBVOLUME=\"/\"\nFSTYPE=\"btrfs\"\nQGROUP=\"\"\nSPACE_LIMIT=\"0.3\"\nFREE_LIMIT=\"0.2\"\nALLOW_USERS=\"\"\nALLOW_GROUPS=\"wheel\"\nSYNC_ACL=\"no\"\nBACKGROUND_COMPARISON=\"yes\"\nNUMBER_CLEANUP=\"yes\"\nNUMBER_MIN_AGE=\"1800\"\nNUMBER_LIMIT=\"5\"\nNUMBER_LIMIT_IMPORTANT=\"5\"\nTIMELINE_CREATE=\"no\"\nTIMELINE_CLEANUP=\"yes\"\nTIMELINE_MIN_AGE=\"1800\"\nTIMELINE_LIMIT_HOURLY=\"0\"\nTIMELINE_LIMIT_DAILY=\"3\"\nTIMELINE_LIMIT_WEEKLY=\"1\"\nTIMELINE_LIMIT_MONTHLY=\"0\"\nTIMELINE_LIMIT_YEARLY=\"0\"\nEMPTY_PRE_POST_CLEANUP=\"yes\"\nEMPTY_PRE_POST_MIN_AGE=\"1800\"\n"
}

pub fn generate_limine_hook() -> &'static str {
    "[Trigger]\nOperation = Install\nOperation = Upgrade\nOperation = Remove\nType = Package\nTarget = linux\nTarget = linux-zen\nTarget = linux-lts\nTarget = linux-cachyos\nTarget = linux-kyokai-gaming\nTarget = intel-ucode\nTarget = amd-ucode\nTarget = limine\n\n[Action]\nDescription = Syncing KyokaiLinux Limine boot configuration...\nWhen = PostTransaction\nExec = /usr/local/bin/kyokai-ctl limine-sync\n"
}

pub fn generate_paccache_hook() -> &'static str {
    "[Trigger]\nOperation = Upgrade\nOperation = Install\nOperation = Remove\nType = Package\nTarget = *\n\n[Action]\nDescription = Pruning pacman cache for KyokaiLinux...\nWhen = PostTransaction\nExec = /usr/bin/paccache -rk2\n"
}

pub fn generate_earlyoom_config() -> &'static str {
    "EARLYOOM_ARGS=\"-m 5 -s 10 -r 60 --avoid '(^|/)(init|systemd|Xorg|wayland|Hyprland|sway|niri|river|labwc|wayfire|kwin_wayland|gnome-shell|xfce4-session|i3|bspwm|dwm|awesome|gamescope|steam|sshd)$' --prefer '(^|/)(chrome|chromium|firefox|Web Content|electron)$'\"\n"
}

pub fn generate_issue() -> &'static str {
    "KyokaiLinux :: \\n :: \\l\nbtrfs zstd:3 :: limine\n\n"
}

pub fn generate_greetd_config(session_cmd: &str) -> String {
    format!(
        "[terminal]\nvt = 1\n\n[default_session]\ncommand = \"tuigreet --time --remember --cmd {}\"\nuser = \"greeter\"\n",
        session_cmd
    )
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

fn write_target(rel: &str, content: &str) -> Result<(), String> {
    let full = Path::new(MOUNT_ROOT).join(rel.trim_start_matches('/'));
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {}", parent.display(), e))?;
    }
    fs::write(&full, content).map_err(|e| format!("Failed to write {}: {}", full.display(), e))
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
    let disk_pt_type = probe
        .disks
        .iter()
        .find(|d| d.path == target.disk_path())
        .map(|d| d.pt_type.as_str())
        .unwrap_or("gpt");
    let (desktop_pkgs, chosen_dm, greetd_cmd) = resolve_desktop_selection(&config.desktop_ids);
    let has_gui = config.desktop_ids.iter().any(|id| id != "minimal-tty");
    let mut pkgs: Vec<&str> = base_packages(
        config.kernel,
        &probe.cpu_vendor,
        config.enable_snapper,
        has_gui,
        config.network_stack,
    );
    for p in gpu_packages(config.gpu, config.kernel) {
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
    progress(0.05, "Preparing disk layout & safety backup".to_string());
    check_cancel(&cancel)?;
    let storage = prepare_storage(config, disk_pt_type, rollback, dry_run, log)?;
    check_cancel(&cancel)?;
    log(format!(
        "Prepared root={} boot={} (partuuid={})",
        storage.root_partition, storage.boot_partition, storage.boot_partuuid
    ));
    progress(0.14, "Ranking fastest Arch mirrors".to_string());
    let mut ranked_mirrorlist = String::new();
    let use_cachyos = config.kernel == KernelChoice::LinuxCachyos;
    let use_multilib = config.gaming_preset;
    if dry_run {
        if let Some(m) = &config.selected_mirror_url {
            log(format!("[dry-run] using selected mirror {}", m));
        } else {
            log("[dry-run] ranking top 5 Arch mirrors by download speed".to_string());
        }
        if use_cachyos {
            log("[dry-run] enabling [cachyos] repo (key F3B607488DB35A47) for linux-cachyos".to_string());
        }
        if use_multilib {
            log("[dry-run] enabling [multilib] and gaming preset (gamemode, mangohud, lib32)".to_string());
        }
    } else {
        let candidates = crate::mirror::collect_candidates();
        let mut top = crate::mirror::rank_mirrors(&candidates, 5);
        if let Some(preferred) = &config.selected_mirror_url {
            top.retain(|m| &m.url != preferred);
            top.insert(
                0,
                crate::mirror::RankedMirror {
                    url: preferred.clone(),
                    speed_bps: config.selected_mirror_speed_bps.unwrap_or(0),
                },
            );
            top.truncate(5);
        }
        if !top.is_empty() {
            log(format!(
                "Top mirror: {} ({})",
                top[0].url,
                crate::mirror::format_speed(top[0].speed_bps)
            ));
            ranked_mirrorlist = crate::mirror::render_mirrorlist(&top);
            let _ = fs::write("/etc/pacman.d/mirrorlist", &ranked_mirrorlist);
        }
        if use_cachyos {
            run_cmd(
                "pacman-key",
                &[
                    "--recv-keys",
                    "F3B607488DB35A47",
                    "--keyserver",
                    "keyserver.ubuntu.com",
                ],
                log,
            )?;
            run_cmd("pacman-key", &["--lsign-key", "F3B607488DB35A47"], log)?;
            fs::write("/etc/pacman.d/cachyos-mirrorlist", generate_cachyos_mirrorlist())
                .map_err(|e| format!("Failed to write cachyos-mirrorlist: {}", e))?;
        }
    }
    check_cancel(&cancel)?;
    progress(0.22, format!("Installing {} packages", pkgs.len()));
    if dry_run {
        log(format!("[dry-run] pacstrap -K {} {}", MOUNT_ROOT, pkgs.join(" ")));
        std::thread::sleep(std::time::Duration::from_millis(250));
    } else if use_cachyos || use_multilib {
        let tmp_conf = "/tmp/kyokai-pacman.conf";
        fs::write(tmp_conf, generate_pacman_conf(use_cachyos, use_multilib))
            .map_err(|e| format!("Failed to write {}: {}", tmp_conf, e))?;
        let mut args = vec!["-K", "-C", tmp_conf, MOUNT_ROOT];
        args.extend(pkgs.iter().copied());
        let res = run_cmd("pacstrap", &args, log);
        let _ = fs::remove_file(tmp_conf);
        res?;
    } else {
        let mut args = vec!["-K", MOUNT_ROOT];
        args.extend(pkgs.iter().copied());
        run_cmd("pacstrap", &args, log)?;
    }
    check_cancel(&cancel)?;
    progress(0.55, "Writing fstab, locale (en_US.UTF-8), and branding".to_string());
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
    let limine_conf = generate_limine_conf(&meta);
    if dry_run {
        log("[dry-run] writing /etc/fstab (btrfs compress=zstd:3)".to_string());
        log("[dry-run] writing /etc/os-release (KyokaiLinux)".to_string());
        log("[dry-run] writing /etc/fastfetch/config.jsonc & /etc/kyokai/logo.txt".to_string());
        log("[dry-run] enabling earlyoom, irqbalance, ananicy-cpp, zram, journald cap".to_string());
        log("[dry-run] writing /boot/limine.conf".to_string());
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
        write_target("/etc/os-release", &generate_os_release())?;
        write_target("/etc/lsb-release", &generate_lsb_release())?;
        write_target("/etc/issue", generate_issue())?;
        write_target("/etc/motd", "KyokaiLinux :: run kyokai-ctl status\n")?;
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
        write_target(
            "/etc/kyokai/kyokai-repo.conf",
            "[kyokai]\nSigLevel = Optional TrustAll\nServer = https://munumajlu3m.github.io/KyokaiLinux/repo/$arch\n",
        )?;
        write_target("/etc/default/earlyoom", generate_earlyoom_config())?;
        write_target(
            "/etc/systemd/system.conf.d/00-kyokai.conf",
            "[Manager]\nDefaultTimeoutStopSec=15s\n",
        )?;
        write_target(
            "/etc/systemd/oomd.conf.d/00-kyokai.conf",
            "[OOM]\nSwapUsedLimit=95%\nDefaultMemoryPressureDurationSec=20s\n",
        )?;
        write_target(
            "/etc/systemd/coredump.conf.d/00-kyokai.conf",
            generate_coredump_config(),
        )?;
        write_target("/etc/tmpfiles.d/kyokai.conf", generate_tmpfiles_config())?;
        write_target(
            "/etc/udev/rules.d/60-kyokai-io.rules",
            generate_io_udev_rules(),
        )?;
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
        if config.network_stack == NetworkStack::SystemdNetworkdIwd {
            write_target(
                "/etc/systemd/network/20-wired.network",
                "[Match]\nName=en* eth*\n\n[Network]\nDHCP=yes\nIPv6PrivacyExtensions=yes\n",
            )?;
            write_target(
                "/etc/systemd/network/25-wireless.network",
                "[Match]\nName=wl*\n\n[Network]\nDHCP=yes\nIPv6PrivacyExtensions=yes\n",
            )?;
        }
        write_target("/etc/kyokai/logo.txt", generate_fastfetch_logo())?;
        write_target("/etc/fastfetch/config.jsonc", generate_fastfetch_config())?;
        write_target(
            "/etc/skel/.config/fastfetch/config.jsonc",
            generate_fastfetch_config(),
        )?;
        write_target(
            "/etc/skel/.bashrc",
            "export PATH=\"$HOME/.local/bin:$PATH\"\nalias clean='sudo kyokai-ctl clean'\nalias snap='sudo kyokai-ctl snapshot-list'\nif [ -t 1 ] && [ -x /usr/local/bin/kyokai-ctl ]; then\n    /usr/local/bin/kyokai-ctl welcome --once\nfi\n",
        )?;
        write_target(
            "/etc/profile.d/kyokai-welcome.sh",
            "case \"$-\" in\n    *i*)\n        if [ \"$(id -u)\" -ne 0 ] && [ -x /usr/local/bin/kyokai-ctl ]; then\n            /usr/local/bin/kyokai-ctl welcome --once\n        fi\n        ;;\nesac\n",
        )?;
        write_target(
            "/etc/xdg/autostart/kyokai-welcome.desktop",
            "[Desktop Entry]\nType=Application\nName=KyokaiLinux Welcome\nExec=/usr/local/bin/kyokai-ctl welcome-desktop\nTerminal=false\nNoDisplay=true\n",
        )?;
        write_target("/etc/systemd/zram-generator.conf", generate_zram_config())?;
        write_target(
            "/etc/systemd/journald.conf.d/00-kyokai.conf",
            generate_journald_config(),
        )?;
        write_target("/etc/sysctl.d/99-kyokai.conf", generate_sysctl_config())?;
        write_target(
            "/etc/pacman.d/hooks/80-kyokai-bootspace.hook",
            generate_bootspace_hook(),
        )?;
        write_target(
            "/etc/pacman.d/hooks/90-kyokai-limine.hook",
            generate_limine_hook(),
        )?;
        write_target(
            "/etc/pacman.d/hooks/95-kyokai-paccache.hook",
            generate_paccache_hook(),
        )?;
        write_target(
            "/etc/systemd/system/kyokai-btrfs-scrub.service",
            "[Unit]\nDescription=KyokaiLinux Monthly Btrfs Scrub\n\n[Service]\nType=oneshot\nExecStart=/usr/bin/btrfs scrub start -B /\n",
        )?;
        write_target(
            "/etc/systemd/system/kyokai-btrfs-scrub.timer",
            "[Unit]\nDescription=Monthly Btrfs Scrub Timer\n\n[Timer]\nOnCalendar=monthly\nPersistent=true\n\n[Install]\nWantedBy=timers.target\n",
        )?;
        write_target(
            "/etc/systemd/system/kyokai-btrfs-balance.service",
            "[Unit]\nDescription=KyokaiLinux Filtered Btrfs Balance\n\n[Service]\nType=oneshot\nExecStart=/usr/bin/btrfs balance start -dusage=50 -musage=50 /\n",
        )?;
        write_target(
            "/etc/systemd/system/kyokai-btrfs-balance.timer",
            "[Unit]\nDescription=Monthly Btrfs Balance Timer\n\n[Timer]\nOnCalendar=monthly\nPersistent=true\n\n[Install]\nWantedBy=timers.target\n",
        )?;
        write_target(
            "/etc/systemd/system/kyokai-cleanup.service",
            "[Unit]\nDescription=KyokaiLinux Weekly Cache and Log Cleanup\n\n[Service]\nType=oneshot\nExecStart=/usr/local/bin/kyokai-ctl clean --auto\n",
        )?;
        write_target(
            "/etc/systemd/system/kyokai-cleanup.timer",
            "[Unit]\nDescription=Weekly Cleanup Timer\n\n[Timer]\nOnCalendar=weekly\nPersistent=true\n\n[Install]\nWantedBy=timers.target\n",
        )?;
        write_target(
            "/etc/kyokai/boot.json",
            &serde_json::to_string_pretty(&meta)
                .map_err(|e| format!("Failed to serialize boot meta: {}", e))?,
        )?;
        write_target("/boot/limine.conf", &limine_conf)?;
        if config.enable_snapper {
            write_target("/etc/snapper/configs/root", generate_snapper_config())?;
            write_target("/etc/conf.d/snapper", "SNAPPER_CONFIGS=\"root\"\n")?;
        }
        if chosen_dm == Some("greetd") {
            if let Some(cmd) = greetd_cmd {
                write_target("/etc/greetd/config.toml", &generate_greetd_config(cmd))?;
            }
        }
        if let Ok(self_ctl) = Path::new("/usr/local/bin/kyokai-ctl").canonicalize() {
            let dst = Path::new(MOUNT_ROOT).join("usr/local/bin/kyokai-ctl");
            if let Some(p) = dst.parent() {
                let _ = fs::create_dir_all(p);
            }
            let _ = fs::copy(self_ctl, &dst);
            let link = Path::new(MOUNT_ROOT).join("usr/local/bin/kyokai-update");
            let _ = fs::remove_file(&link);
            #[cfg(unix)]
            {
                let _ = std::os::unix::fs::symlink("/usr/local/bin/kyokai-ctl", &link);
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
    progress(0.72, "Configuring timezone, user, audio, and timers".to_string());
    if dry_run {
        log(format!(
            "[dry-run] timezone={}, user={}, enable NetworkManager, fstrim, paccache, btrfs timers",
            config.timezone, config.username
        ));
        if let Some(dm) = chosen_dm {
            log(format!("[dry-run] enable display manager {}", dm));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    } else {
        let root_pw = if config.root_same_as_user {
            &config.password
        } else {
            &config.root_password
        };
        let net_script = match config.network_stack {
            NetworkStack::NetworkManager => "systemctl enable NetworkManager.service\n",
            NetworkStack::SystemdNetworkdIwd => {
                "ln -sf /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf\nsystemctl enable systemd-networkd.service systemd-resolved.service iwd.service\n"
            }
        };
        let mut chroot_script = format!(
            "ln -sf /usr/share/zoneinfo/{tz} /etc/localtime\n\
hwclock --systohc\n\
locale-gen\n\
mkinitcpio -P\n\
useradd -m -G wheel,audio,video,input,storage,network -s /bin/bash {user}\n\
printf '%s:%s\\n' '{user}' '{pw}' | chpasswd\n\
printf 'root:%s\\n' '{rpw}' | chpasswd\n\
echo '%wheel ALL=(ALL:ALL) ALL' > /etc/sudoers.d/10-wheel\n\
chmod 440 /etc/sudoers.d/10-wheel\n\
chmod 755 /usr/local/bin/kyokai-ctl 2>/dev/null || true\n\
{net_script}\
systemctl enable earlyoom.service\n\
systemctl enable irqbalance.service\n\
systemctl enable ananicy-cpp.service\n\
systemctl enable systemd-oomd.service\n\
systemctl enable fstrim.timer\n\
systemctl enable paccache.timer\n\
systemctl enable kyokai-btrfs-scrub.timer\n\
systemctl enable kyokai-btrfs-balance.timer\n\
systemctl enable kyokai-cleanup.timer\n\
systemctl --global enable pipewire.service pipewire-pulse.service wireplumber.service\n",
            tz = config.timezone,
            user = config.username.trim(),
            pw = escape_single_quotes(&config.password),
            rpw = escape_single_quotes(root_pw),
            net_script = net_script,
        );
        if config.enable_snapper {
            chroot_script.push_str(
                "systemctl enable snapper-cleanup.timer\n",
            );
        }
        if let Some(dm) = chosen_dm {
            chroot_script.push_str(&format!("systemctl enable {}.service\n", dm));
        }
        if config.gpu == GpuChoice::QemuVirtio {
            chroot_script.push_str("systemctl enable qemu-guest-agent.service\n");
        } else if config.gpu == GpuChoice::VmwareSvga {
            chroot_script.push_str("systemctl enable vmtoolsd.service\n");
        } else if config.gpu == GpuChoice::VirtualBox {
            chroot_script.push_str("systemctl enable vboxservice.service\n");
        }
        chroot_cmd(&chroot_script, log)?;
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
        let _ = Command::new("sync").status();
        let mut unmount_only = rollback.actions().to_vec();
        unmount_only.reverse();
        for act in unmount_only {
            if let crate::model::RollbackAction::Unmount { mountpoint } = act {
                let _ = Command::new("umount")
                    .args(["-R", &mountpoint.to_string_lossy()])
                    .status();
            }
        }
    }
    rollback.clear_committed();
    progress(1.0, "Installation complete — KyokaiLinux".to_string());
    Ok(())
}

fn escape_single_quotes(input: &str) -> String {
    input.replace('\'', "'\"'\"'")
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
            .status();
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
