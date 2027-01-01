use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const BTRFS_OPTS: &str = "noatime,compress=zstd:3,space_cache=v2";
pub const MAX_LIMINE_SNAPSHOTS: usize = 2;
pub const NFT_STORAGE_RULE: &str =
    "ip saddr { 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 } tcp dport 8090 accept";

pub const KYOKAI_ALIASES: &[(&str, &str)] = &[
    ("kyokai-update", "update"),
    ("kyokai-status", "status"),
    ("kyokai-doctor", "doctor"),
    ("kyokai-clean", "clean"),
    ("kyokai-export", "export"),
    ("kyokai-restore", "restore"),
    ("kyokai-rollback", "rollback"),
    ("kyokai-mirrors", "rank-mirrors"),
    ("kyokai-limine", "limine-sync"),
    ("kyokai-boot-repair", "boot-repair"),
    ("kyokai-news", "check-news"),
    ("kyokai-balance", "balance-smart"),
    ("kyokai-nodatacow", "nodatacow"),
    ("kyokai-welcome", "welcome"),
    ("kyokai-fastfetch", "fastfetch"),
    ("kyokai-storage", "storage"),
    ("kyokai-screenshot", "screenshot"),
];

pub const DEFAULT_MIRRORS: &[&str] = &[
    "https://mirror.yandex.ru/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
    "https://fastly.mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirrors.edge.kernel.org/archlinux/$repo/os/$arch",
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirror.leaseweb.net/archlinux/$repo/os/$arch",
    "https://mirror.nl.leaseweb.net/archlinux/$repo/os/$arch",
    "https://mirror.de.leaseweb.net/archlinux/$repo/os/$arch",
    "https://europe.mirror.pkgbuild.com/$repo/os/$arch",
    "https://america.mirror.pkgbuild.com/$repo/os/$arch",
    "https://asia.mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirror.f4st.host/archlinux/$repo/os/$arch",
    "https://mirror.cyberbits.eu/archlinux/$repo/os/$arch",
    "https://mirror.aria-on-the-planet.es/archlinux/$repo/os/$arch",
    "https://mirrors.ustc.edu.cn/archlinux/$repo/os/$arch",
    "https://mirrors.tuna.tsinghua.edu.cn/archlinux/$repo/os/$arch",
    "https://mirror.truenetwork.ru/archlinux/$repo/os/$arch",
];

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotRef {
    pub number: u64,
    pub label: String,
    pub kernel_vmlinuz: Option<String>,
    pub kernel_initramfs: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelBootEntry {
    pub name: String,
    pub vmlinuz: String,
    pub initramfs: String,
}

#[derive(Debug, Clone)]
pub struct RankedMirror {
    pub url: String,
    pub speed_bps: u64,
    pub latency_ms: u64,
}

pub fn is_root() -> bool {
    let Ok(status) = fs::read_to_string("/proc/self/status") else {
        return false;
    };
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            return rest.split_whitespace().nth(1) == Some("0");
        }
    }
    false
}

pub fn format_speed(bps: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    let b = bps as f64;
    if b >= MIB {
        format!("{:.1} MB/s", b / MIB)
    } else if b >= KIB {
        format!("{:.0} KB/s", b / KIB)
    } else {
        format!("{} B/s", bps)
    }
}

pub fn format_latency(ms: u64) -> String {
    if ms == 0 {
        "<1 ms".to_string()
    } else {
        format!("{} ms", ms)
    }
}

pub fn parse_curl_ping_ms(output: &str) -> Option<u64> {
    let mut parts = output.split_whitespace();
    let code = parts.next()?;
    let ttfb_str = parts.next()?;
    if code != "200" && code != "206" {
        return None;
    }
    let secs = ttfb_str.parse::<f64>().ok()?;
    if secs <= 0.0 {
        return None;
    }
    Some((secs * 1000.0).round().max(1.0) as u64)
}

pub fn parse_curl_speed(output: &str) -> Option<u64> {
    let mut parts = output.split_whitespace();
    let code = parts.next()?;
    let speed_str = parts.next()?;
    if code != "200" && code != "206" {
        return None;
    }
    let speed = speed_str.parse::<f64>().ok()?;
    if speed <= 0.0 {
        return None;
    }
    Some(speed as u64)
}

pub fn extract_mirrors_from_mirrorlist(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Server")
            && let Some((_, url)) = rest.split_once('=')
        {
            let u = url.trim().to_string();
            if u.starts_with("https://") && !out.contains(&u) {
                out.push(u);
            }
        }
    }
    out
}

pub fn scan_boot_kernels(boot_dir: &Path) -> Vec<KernelBootEntry> {
    let Ok(entries) = fs::read_dir(boot_dir) else {
        return Vec::new();
    };
    let mut kernels = Vec::new();
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().to_string();
        if let Some(suffix) = file.strip_prefix("vmlinuz-") {
            let initramfs = format!("initramfs-{}.img", suffix);
            if boot_dir.join(&initramfs).exists() {
                kernels.push(KernelBootEntry {
                    name: suffix.to_string(),
                    vmlinuz: file,
                    initramfs,
                });
            }
        }
    }
    kernels.sort_by_key(|k| {
        let prio = match k.name.as_str() {
            "linux-cachyos" => 0,
            "linux-kyokai-gaming" => 1,
            "linux-zen" => 2,
            "linux" => 3,
            "linux-lts" => 4,
            _ => 5,
        };
        (prio, k.name.clone())
    });
    kernels
}

pub fn render_limine_conf(
    meta: &BootMeta,
    kernels: &[KernelBootEntry],
    snapshots: &[SnapshotRef],
) -> String {
    let fallback_kernel = KernelBootEntry {
        name: meta
            .kernel_vmlinuz
            .strip_prefix("vmlinuz-")
            .unwrap_or("linux")
            .to_string(),
        vmlinuz: meta.kernel_vmlinuz.clone(),
        initramfs: meta.kernel_initramfs.clone(),
    };
    let active_kernels: Vec<&KernelBootEntry> = if kernels.is_empty() {
        vec![&fallback_kernel]
    } else {
        kernels.iter().collect()
    };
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
    out.push_str("term_foreground: e5e5e5\n\n");
    let extra = meta.extra_cmdline.trim();
    for k in &active_kernels {
        let mut cmdline = format!(
            "root=UUID={} rootflags=subvol=@,{} rw quiet loglevel=3 nowatchdog",
            meta.root_uuid, BTRFS_OPTS
        );
        if !extra.is_empty() {
            cmdline.push(' ');
            cmdline.push_str(extra);
        }
        out.push_str(&format!("/KyokaiLinux ({})\n", k.name));
        out.push_str("    protocol: linux\n");
        out.push_str(&format!("    path: boot():/{}\n", k.vmlinuz));
        if let Some(ucode) = &meta.cpu_ucode {
            out.push_str(&format!("    module_path: boot():/{}\n", ucode));
        }
        out.push_str(&format!("    module_path: boot():/{}\n", k.initramfs));
        out.push_str(&format!("    cmdline: {}\n\n", cmdline));
    }
    let primary = active_kernels[0];
    let rescue_kernel = active_kernels
        .iter()
        .find(|k| k.name == "linux-lts")
        .copied()
        .unwrap_or(primary);
    out.push_str(&format!("/KyokaiLinux ({}, recovery)\n", rescue_kernel.name));
    out.push_str("    protocol: linux\n");
    out.push_str(&format!("    path: boot():/{}\n", rescue_kernel.vmlinuz));
    if let Some(ucode) = &meta.cpu_ucode {
        out.push_str(&format!("    module_path: boot():/{}\n", ucode));
    }
    out.push_str(&format!("    module_path: boot():/{}\n", rescue_kernel.initramfs));
    out.push_str(&format!(
        "    cmdline: root=UUID={} rootflags=subvol=@,{} rw systemd.unit=rescue.target\n",
        meta.root_uuid, BTRFS_OPTS
    ));
    out.push_str("\n/KyokaiLinux (RAM rescue shell)\n");
    out.push_str("    protocol: linux\n");
    out.push_str(&format!("    path: boot():/{}\n", rescue_kernel.vmlinuz));
    if let Some(ucode) = &meta.cpu_ucode {
        out.push_str(&format!("    module_path: boot():/{}\n", ucode));
    }
    out.push_str(&format!("    module_path: boot():/{}\n", rescue_kernel.initramfs));
    out.push_str("    cmdline: break=premount loglevel=3\n");
    if meta.enable_snapper {
        for snap in snapshots.iter().take(MAX_LIMINE_SNAPSHOTS) {
            let vml = snap
                .kernel_vmlinuz
                .as_deref()
                .unwrap_or(&rescue_kernel.vmlinuz);
            let initrd = snap
                .kernel_initramfs
                .as_deref()
                .unwrap_or(&rescue_kernel.initramfs);
            out.push_str(&format!(
                "\n/KyokaiLinux (snapshot #{}: {})\n",
                snap.number, snap.label
            ));
            out.push_str("    protocol: linux\n");
            out.push_str(&format!("    path: boot():/{}\n", vml));
            if let Some(ucode) = &meta.cpu_ucode {
                out.push_str(&format!("    module_path: boot():/{}\n", ucode));
            }
            out.push_str(&format!("    module_path: boot():/{}\n", initrd));
            out.push_str(&format!(
                "    cmdline: root=UUID={} rootflags=subvol=@snapshots/{}/snapshot,{} ro quiet loglevel=3\n",
                meta.root_uuid, snap.number, BTRFS_OPTS
            ));
        }
    }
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

pub fn patch_nftables_storage_rule(raw: &str, enable: bool) -> Option<String> {
    let has_rule = raw.contains("tcp dport 8090 accept");
    if !enable {
        if !has_rule {
            return None;
        }
        let filtered: Vec<&str> = raw
            .lines()
            .filter(|l| !l.contains("tcp dport 8090 accept"))
            .collect();
        return Some(filtered.join("\n") + "\n");
    }
    if has_rule {
        return None;
    }
    let mut lines: Vec<String> = Vec::new();
    let mut in_input = false;
    let mut depth = 0i32;
    let mut inserted = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if !in_input && trimmed.starts_with("chain input") && trimmed.contains('{') {
            in_input = true;
            depth = 1;
            lines.push(line.to_string());
            continue;
        }
        if in_input && !inserted {
            let opens = line.chars().filter(|c| *c == '{').count() as i32;
            let closes = line.chars().filter(|c| *c == '}').count() as i32;
            if depth + opens - closes <= 0 && closes > 0 {
                lines.push(format!("        {}", NFT_STORAGE_RULE));
                inserted = true;
                in_input = false;
                depth = 0;
            } else {
                depth += opens - closes;
            }
        }
        lines.push(line.to_string());
    }
    if inserted {
        Some(lines.join("\n") + "\n")
    } else {
        None
    }
}
