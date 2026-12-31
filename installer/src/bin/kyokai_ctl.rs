use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BootMeta {
    kernel_vmlinuz: String,
    kernel_initramfs: String,
    root_uuid: String,
    cpu_ucode: Option<String>,
    extra_cmdline: String,
    windows_esp_partuuid: Option<String>,
    timeout_secs: u32,
    enable_snapper: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SnapshotRef {
    number: u64,
    label: String,
}

const BTRFS_OPTS: &str = "noatime,compress=zstd:3,space_cache=v2,discard=async";
const BOOT_META_PATH: &str = "/etc/kyokai/boot.json";
const LIMINE_CONF_PATH: &str = "/boot/limine.conf";
const GITHUB_URL: &str = "https://github.com/munumaJlu3m/KyokaiLinux";
const TELEGRAM_URL: &str = "https://t.me/kyokailinux";
const HANDBOOK_URL: &str = "https://munumajlu3m.github.io/KyokaiLinux/";
const DISCORD_INFO: &str = "https://github.com/munumaJlu3m/KyokaiLinux#community (invite soon)";
const MAX_LIMINE_SNAPSHOTS: usize = 2;
const MIN_BOOT_FREE_BYTES: u64 = 60 * 1024 * 1024;
const KYOKAI_REPO_DB: &str = "https://munumajlu3m.github.io/KyokaiLinux/repo/x86_64/kyokai.db";

const DEFAULT_MIRRORS: &[&str] = &[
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
    "https://asia.mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirrors.ustc.edu.cn/archlinux/$repo/os/$arch",
];

fn latest_snapshots(root_dir: &Path, limit: usize) -> Vec<SnapshotRef> {
    let Ok(entries) = fs::read_dir(root_dir) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Ok(num) = name.parse::<u64>() else {
            continue;
        };
        if num == 0 {
            continue;
        }
        let snap_path = entry.path().join("snapshot");
        if !snap_path.is_dir() {
            continue;
        }
        let info_xml = entry.path().join("info.xml");
        let desc = fs::read_to_string(&info_xml)
            .ok()
            .and_then(|xml| extract_xml_tag(&xml, "description"))
            .unwrap_or_else(|| "snapshot".to_string());
        let label = desc.trim().chars().take(28).collect::<String>();
        found.push(SnapshotRef {
            number: num,
            label: if label.is_empty() {
                "snapshot".to_string()
            } else {
                label
            },
        });
    }
    found.sort_by(|a, b| b.number.cmp(&a.number));
    found.truncate(limit.min(MAX_LIMINE_SNAPSHOTS));
    found
}

fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)?;
    Some(xml[start..start + end].to_string())
}

fn render_limine(meta: &BootMeta, snapshots: &[SnapshotRef]) -> String {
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
    let mut cmdline = format!(
        "root=UUID={} rootflags=subvol=@,{} rw quiet loglevel=3",
        meta.root_uuid, BTRFS_OPTS
    );
    if !meta.extra_cmdline.trim().is_empty() {
        cmdline.push(' ');
        cmdline.push_str(meta.extra_cmdline.trim());
    }
    out.push_str("/KyokaiLinux\n");
    out.push_str("    protocol: linux\n");
    out.push_str(&format!("    path: boot():/{}\n", meta.kernel_vmlinuz));
    if let Some(ucode) = &meta.cpu_ucode {
        out.push_str(&format!("    module_path: boot():/{}\n", ucode));
    }
    out.push_str(&format!("    module_path: boot():/{}\n", meta.kernel_initramfs));
    out.push_str(&format!("    cmdline: {}\n", cmdline));
    out.push_str("\n/KyokaiLinux (recovery)\n");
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
    if meta.enable_snapper {
        for snap in snapshots.iter().take(MAX_LIMINE_SNAPSHOTS) {
            out.push_str(&format!(
                "\n/KyokaiLinux (snapshot #{}: {})\n",
                snap.number, snap.label
            ));
            out.push_str("    protocol: linux\n");
            out.push_str(&format!("    path: boot():/{}\n", meta.kernel_vmlinuz));
            if let Some(ucode) = &meta.cpu_ucode {
                out.push_str(&format!("    module_path: boot():/{}\n", ucode));
            }
            out.push_str(&format!("    module_path: boot():/{}\n", meta.kernel_initramfs));
            out.push_str(&format!(
                "    cmdline: root=UUID={} rootflags=subvol=@snapshots/{}/snapshot,{} rw quiet loglevel=3\n",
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

fn welcome_marker_path() -> Option<PathBuf> {
    let home = env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".config/kyokai/.welcomed"))
}

fn mark_welcomed() {
    if let Some(marker) = welcome_marker_path() {
        if let Some(parent) = marker.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(marker, "1\n");
    }
}

fn already_welcomed() -> bool {
    welcome_marker_path().map(|p| p.exists()).unwrap_or(false)
}

fn cmd_welcome(once: bool) -> Result<(), String> {
    if once && already_welcomed() {
        return Ok(());
    }
    println!();
    println!("  KyokaiLinux  ::  btrfs zstd:3  ::  limine");
    println!();
    println!("  Handbook  :: {}", HANDBOOK_URL);
    println!("  GitHub    :: {}", GITHUB_URL);
    println!("  Telegram  :: {}", TELEGRAM_URL);
    println!("  Discord   :: {}", DISCORD_INFO);
    println!();
    println!("  Commands:");
    println!("    kyokai-update             update configs from GitHub");
    println!("    kyokai-ctl status         health, zram, /boot, .pacnew");
    println!("    kyokai-ctl clean [--deep] prune cache, logs, thumbnails");
    println!("    kyokai-ctl export [file]  save installed package list");
    println!("    kyokai-ctl restore <file> restore package list");
    println!("    kyokai-ctl rank-mirrors   pick top 5 fastest mirrors");
    println!("    kyokai-ctl limine-sync    rebuild limine.conf + 1-2 snapshots");
    println!("    kyokai-ctl welcome        show this screen again");
    println!();
    if once {
        mark_welcomed();
    }
    Ok(())
}

fn cmd_welcome_desktop() -> Result<(), String> {
    if already_welcomed() {
        return Ok(());
    }
    let body = format!(
        "Handbook: {}\nGitHub: {}\nTelegram: {}\nDiscord: {}",
        HANDBOOK_URL, GITHUB_URL, TELEGRAM_URL, DISCORD_INFO
    );
    let sent = Command::new("notify-send")
        .args(["-u", "normal", "-t", "15000", "Welcome to KyokaiLinux", &body])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if sent {
        mark_welcomed();
    }
    Ok(())
}

fn cmd_limine_sync() -> Result<(), String> {
    let raw = fs::read_to_string(BOOT_META_PATH)
        .map_err(|e| format!("Failed to read {}: {}", BOOT_META_PATH, e))?;
    let meta: BootMeta = serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to parse {}: {}", BOOT_META_PATH, e))?;
    let snaps = if meta.enable_snapper {
        latest_snapshots(Path::new("/.snapshots"), MAX_LIMINE_SNAPSHOTS)
    } else {
        Vec::new()
    };
    let conf = render_limine(&meta, &snaps);
    let tmp = "/boot/.limine.conf.tmp";
    fs::write(tmp, conf).map_err(|e| format!("Failed to write {}: {}", tmp, e))?;
    fs::rename(tmp, LIMINE_CONF_PATH)
        .map_err(|e| format!("Failed to move into {}: {}", LIMINE_CONF_PATH, e))?;
    println!(
        "Synced {} ({} snapshot entry/entries)",
        LIMINE_CONF_PATH,
        snaps.len()
    );
    Ok(())
}

fn parse_df_avail_bytes(output: &str) -> Option<u64> {
    let line = output.lines().nth(1)?;
    line.split_whitespace().next()?.parse::<u64>().ok()
}

fn boot_free_bytes() -> Option<u64> {
    let out = Command::new("df")
        .args(["-B1", "--output=avail", "/boot"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_df_avail_bytes(&String::from_utf8_lossy(&out.stdout))
}

fn cmd_check_boot() -> Result<(), String> {
    if !Path::new("/boot").exists() {
        return Ok(());
    }
    let Some(avail) = boot_free_bytes() else {
        return Ok(());
    };
    if avail < MIN_BOOT_FREE_BYTES {
        return Err(format!(
            "/boot has only {} MiB free (need at least {} MiB). Clean old kernels before upgrading.",
            avail / (1024 * 1024),
            MIN_BOOT_FREE_BYTES / (1024 * 1024)
        ));
    }
    Ok(())
}

fn format_speed(bps: u64) -> String {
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

fn parse_curl_speed(output: &str) -> Option<u64> {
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

fn cmd_rank_mirrors() -> Result<(), String> {
    let mut candidates = Vec::new();
    for m in DEFAULT_MIRRORS {
        let s = (*m).to_string();
        if !candidates.contains(&s) {
            candidates.push(s);
        }
    }
    if let Ok(raw) = fs::read_to_string("/etc/pacman.d/mirrorlist") {
        for line in raw.lines() {
            if let Some(rest) = line.trim().strip_prefix("Server") {
                if let Some((_, url)) = rest.split_once('=') {
                    let u = url.trim().to_string();
                    if u.starts_with("https://") && !candidates.contains(&u) {
                        candidates.push(u);
                    }
                }
            }
        }
    }
    candidates.truncate(20);
    let handles: Vec<_> = candidates
        .into_iter()
        .map(|m| {
            thread::spawn(move || {
                let extra_url =
                    m.replace("$repo", "extra").replace("$arch", "x86_64") + "/extra.db";
                let out = Command::new("curl")
                    .args([
                        "-sL",
                        "-r",
                        "0-2097151",
                        "--max-time",
                        "4",
                        "--connect-timeout",
                        "2",
                        "-o",
                        "/dev/null",
                        "-w",
                        "%{http_code} %{speed_download}",
                        &extra_url,
                    ])
                    .output()
                    .ok()?;
                if let Some(speed) = parse_curl_speed(&String::from_utf8_lossy(&out.stdout)) {
                    return Some((speed, m));
                }
                let core_url =
                    m.replace("$repo", "core").replace("$arch", "x86_64") + "/core.db";
                let fallback = Command::new("curl")
                    .args([
                        "-sL",
                        "--max-time",
                        "3",
                        "--connect-timeout",
                        "2",
                        "-o",
                        "/dev/null",
                        "-w",
                        "%{http_code} %{speed_download}",
                        &core_url,
                    ])
                    .output()
                    .ok()?;
                let speed = parse_curl_speed(&String::from_utf8_lossy(&fallback.stdout))?;
                Some((speed, m))
            })
        })
        .collect();
    let mut ranked = Vec::new();
    for h in handles {
        if let Ok(Some(item)) = h.join() {
            ranked.push(item);
        }
    }
    if ranked.is_empty() {
        return Err("No reachable mirrors found".to_string());
    }
    ranked.sort_by(|a, b| b.0.cmp(&a.0));
    ranked.truncate(5);
    let mut out = String::new();
    for (bps, url) in &ranked {
        println!("  {} :: {}", format_speed(*bps), url);
        out.push_str(&format!("Server = {}\n", url));
    }
    fs::write("/etc/pacman.d/mirrorlist", out)
        .map_err(|e| format!("Failed to write mirrorlist: {}", e))?;
    println!("Updated /etc/pacman.d/mirrorlist with top {} mirrors.", ranked.len());
    Ok(())
}

fn count_pacnew_files(dir: &Path, count: &mut usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            count_pacnew_files(&path, count);
        } else if name.ends_with(".pacnew") {
            *count += 1;
        }
    }
}

fn prune_old_thumbnails() {
    let Ok(users) = fs::read_dir("/home") else {
        return;
    };
    for entry in users.flatten() {
        let thumbs = entry.path().join(".cache/thumbnails");
        if thumbs.is_dir() {
            let _ = Command::new("find")
                .args([
                    &thumbs.to_string_lossy(),
                    "-type",
                    "f",
                    "-mtime",
                    "+30",
                    "-delete",
                ])
                .status();
        }
    }
}

fn prune_dev_caches() {
    let Ok(users) = fs::read_dir("/home") else {
        return;
    };
    for entry in users.flatten() {
        for sub in [".cache/pip", ".cache/npm", ".cache/yay", ".cache/paru/clone"] {
            let dir = entry.path().join(sub);
            if dir.is_dir() {
                let _ = fs::remove_dir_all(&dir);
            }
        }
    }
}

fn list_orphans() -> Vec<String> {
    let Ok(out) = Command::new("pacman").args(["-Qtdq"]).output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_string())
        .collect()
}

fn cmd_clean(auto: bool, deep: bool) -> Result<(), String> {
    println!("KyokaiLinux maintenance starting...");
    let keep = if deep { "-rk1" } else { "-rk2" };
    let _ = Command::new("paccache").args([keep]).status();
    let _ = Command::new("paccache").args(["-ruk0"]).status();
    let _ = Command::new("journalctl")
        .args(["--vacuum-size=128M", "--vacuum-time=2weeks"])
        .status();
    prune_old_thumbnails();
    if deep {
        prune_dev_caches();
        let orphans = list_orphans();
        if !orphans.is_empty() {
            let mut args = vec!["-Rns", "--noconfirm"];
            args.extend(orphans.iter().map(|s| s.as_str()));
            let _ = Command::new("pacman").args(&args).status();
        }
    }
    if !auto {
        let orphans = list_orphans();
        if orphans.is_empty() {
            println!("No orphan packages found.");
        } else {
            println!("Orphan packages ({}): {}", orphans.len(), orphans.join(" "));
            println!("Remove with: sudo kyokai-ctl clean --deep");
        }
        let mut pacnew = 0usize;
        count_pacnew_files(Path::new("/etc"), &mut pacnew);
        if pacnew > 0 {
            println!(".pacnew files in /etc: {} (review with pacdiff)", pacnew);
        }
        let _ = Command::new("btrfs").args(["filesystem", "df", "/"]).status();
    }
    println!("Maintenance complete.");
    Ok(())
}

fn default_export_path() -> PathBuf {
    if let Some(home) = env::var_os("HOME") {
        PathBuf::from(home).join(".config/kyokai/packages.txt")
    } else {
        PathBuf::from("kyokai-packages.txt")
    }
}

fn cmd_export(path_arg: Option<&str>) -> Result<(), String> {
    let out_path = path_arg
        .map(PathBuf::from)
        .unwrap_or_else(default_export_path);
    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let out = Command::new("pacman")
        .args(["-Qqen"])
        .output()
        .map_err(|e| format!("Failed to run pacman: {}", e))?;
    if !out.status.success() {
        return Err("pacman -Qqen failed".to_string());
    }
    let mut pkgs: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    pkgs.sort();
    pkgs.dedup();
    fs::write(&out_path, pkgs.join("\n") + "\n")
        .map_err(|e| format!("Failed to write {}: {}", out_path.display(), e))?;
    println!("Exported {} packages to {}", pkgs.len(), out_path.display());
    Ok(())
}

fn cmd_restore(path_arg: Option<&str>) -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-ctl restore <file>".to_string());
    }
    let in_path = path_arg
        .map(PathBuf::from)
        .unwrap_or_else(default_export_path);
    let raw = fs::read_to_string(&in_path)
        .map_err(|e| format!("Failed to read {}: {}", in_path.display(), e))?;
    let pkgs: Vec<&str> = raw
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    if pkgs.is_empty() {
        return Err("Package list is empty".to_string());
    }
    let mut args = vec!["-S", "--needed"];
    args.extend(pkgs);
    let status = Command::new("pacman")
        .args(&args)
        .status()
        .map_err(|e| format!("Failed to start pacman: {}", e))?;
    if !status.success() {
        return Err("pacman restore failed".to_string());
    }
    Ok(())
}

fn cmd_repo_enable() -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-ctl repo-enable".to_string());
    }
    let ok = Command::new("curl")
        .args(["-fsIL", "--max-time", "5", KYOKAI_REPO_DB])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        return Err("Kyokai repo DB is not published on GitHub Pages yet; use kyokai-update instead.".to_string());
    }
    let conf = fs::read_to_string("/etc/pacman.conf")
        .map_err(|e| format!("Failed to read /etc/pacman.conf: {}", e))?;
    if conf.lines().any(|l| l.trim() == "[kyokai]") {
        println!("[kyokai] is already enabled.");
        return Ok(());
    }
    let updated = format!(
        "{}\n[kyokai]\nSigLevel = Optional TrustAll\nServer = https://munumajlu3m.github.io/KyokaiLinux/repo/$arch\n",
        conf.trim_end()
    );
    fs::write("/etc/pacman.conf", updated)
        .map_err(|e| format!("Failed to write /etc/pacman.conf: {}", e))?;
    println!("Enabled [kyokai] repository in /etc/pacman.conf.");
    Ok(())
}

fn cmd_snapshot_list() -> Result<(), String> {
    if !Path::new("/etc/snapper/configs/root").exists() {
        println!("Snapper is not enabled.");
        return Ok(());
    }
    let status = Command::new("snapper")
        .args(["-c", "root", "list"])
        .status()
        .map_err(|e| format!("Failed to run snapper: {}", e))?;
    if !status.success() {
        return Err("snapper list failed".to_string());
    }
    Ok(())
}

fn cmd_status() -> Result<(), String> {
    println!("KyokaiLinux status");
    println!("──────────────────");
    let _ = Command::new("findmnt")
        .args(["-o", "TARGET,FSTYPE,OPTIONS", "/"])
        .status();
    if let Some(avail) = boot_free_bytes() {
        println!("/boot free :: {} MiB", avail / (1024 * 1024));
    }
    let _ = Command::new("swapon").args(["--show"]).status();
    let orphans = list_orphans();
    println!("Orphans    :: {}", orphans.len());
    let mut pacnew = 0usize;
    count_pacnew_files(Path::new("/etc"), &mut pacnew);
    println!(".pacnew    :: {}", pacnew);
    if let Ok(out) = Command::new("systemctl")
        .args(["--failed", "--no-legend", "--plain"])
        .output()
    {
        let failed = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count();
        println!("Failed     :: {} unit(s)", failed);
    }
    let _ = Command::new("systemctl")
        .args([
            "list-timers",
            "--no-pager",
            "kyokai-*",
            "paccache.timer",
            "fstrim.timer",
        ])
        .status();
    let _ = Command::new("systemctl")
        .args([
            "is-active",
            "earlyoom",
            "irqbalance",
            "ananicy-cpp",
            "systemd-oomd",
        ])
        .status();
    Ok(())
}

fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
        .unwrap_or(false)
}

fn cmd_update() -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-update".to_string());
    }
    let raw_base = "https://raw.githubusercontent.com/munumaJlu3m/KyokaiLinux/main";
    let targets = [
        ("system/os-release", "/etc/os-release"),
        ("system/lsb-release", "/etc/lsb-release"),
        ("system/issue", "/etc/issue"),
        ("system/fastfetch/config.jsonc", "/etc/fastfetch/config.jsonc"),
        ("system/fastfetch/logo.txt", "/etc/kyokai/logo.txt"),
        ("system/pacman.d/hooks/80-kyokai-bootspace.hook", "/etc/pacman.d/hooks/80-kyokai-bootspace.hook"),
        ("system/pacman.d/hooks/90-kyokai-limine.hook", "/etc/pacman.d/hooks/90-kyokai-limine.hook"),
        ("system/pacman.d/hooks/95-kyokai-paccache.hook", "/etc/pacman.d/hooks/95-kyokai-paccache.hook"),
        ("system/sysctl.d/99-kyokai.conf", "/etc/sysctl.d/99-kyokai.conf"),
        ("system/systemd/zram-generator.conf", "/etc/systemd/zram-generator.conf"),
        ("system/systemd/journald.conf.d/00-kyokai.conf", "/etc/systemd/journald.conf.d/00-kyokai.conf"),
        ("system/systemd/coredump.conf.d/00-kyokai.conf", "/etc/systemd/coredump.conf.d/00-kyokai.conf"),
        ("system/systemd/oomd.conf.d/00-kyokai.conf", "/etc/systemd/oomd.conf.d/00-kyokai.conf"),
        ("system/systemd/system.conf.d/00-kyokai.conf", "/etc/systemd/system.conf.d/00-kyokai.conf"),
        ("system/tmpfiles.d/kyokai.conf", "/etc/tmpfiles.d/kyokai.conf"),
        ("system/udev/rules.d/60-kyokai-io.rules", "/etc/udev/rules.d/60-kyokai-io.rules"),
        ("system/default/earlyoom", "/etc/default/earlyoom"),
        ("system/systemd/timers/kyokai-btrfs-scrub.service", "/etc/systemd/system/kyokai-btrfs-scrub.service"),
        ("system/systemd/timers/kyokai-btrfs-scrub.timer", "/etc/systemd/system/kyokai-btrfs-scrub.timer"),
        ("system/systemd/timers/kyokai-btrfs-balance.service", "/etc/systemd/system/kyokai-btrfs-balance.service"),
        ("system/systemd/timers/kyokai-btrfs-balance.timer", "/etc/systemd/system/kyokai-btrfs-balance.timer"),
        ("system/systemd/timers/kyokai-cleanup.service", "/etc/systemd/system/kyokai-cleanup.service"),
        ("system/systemd/timers/kyokai-cleanup.timer", "/etc/systemd/system/kyokai-cleanup.timer"),
    ];
    let mut updated = 0usize;
    let mut failed = 0usize;
    println!("Updating KyokaiLinux configs from GitHub...");
    for (rel, dst) in targets {
        let url = format!("{}/{}", raw_base, rel);
        let tmp = format!("{}.kyokai-tmp", dst);
        if let Some(parent) = Path::new(dst).parent() {
            let _ = fs::create_dir_all(parent);
        }
        let ok = Command::new("curl")
            .args(["-fsSL", "--max-time", "10", "-o", &tmp, &url])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            let size = fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
            if size > 0 && fs::rename(&tmp, dst).is_ok() {
                updated += 1;
                continue;
            }
            let _ = fs::remove_file(&tmp);
        }
        failed += 1;
        eprintln!("  skipped: {}", rel);
    }
    let _ = Command::new("systemctl").args(["daemon-reload"]).status();
    let _ = Command::new("sysctl").args(["--system"]).status();
    let _ = Command::new("systemd-tmpfiles").args(["--create"]).status();
    let _ = Command::new("udevadm").args(["control", "--reload"]).status();
    if Path::new(BOOT_META_PATH).exists() {
        let _ = cmd_limine_sync();
    }
    let has_kyokai_repo = fs::read_to_string("/etc/pacman.conf")
        .map(|c| c.lines().any(|l| l.trim() == "[kyokai]"))
        .unwrap_or(false);
    if has_kyokai_repo {
        let repo_ok = Command::new("curl")
            .args(["-fsIL", "--max-time", "5", KYOKAI_REPO_DB])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if repo_ok {
            let _ = Command::new("pacman")
                .args(["-Sy", "--needed", "--noconfirm", "kyokai/kyokai-core"])
                .status();
        }
    }
    println!("Updated {} file(s), {} skipped.", updated, failed);
    if updated == 0 && failed > 0 {
        return Err("No files could be downloaded from GitHub".to_string());
    }
    Ok(())
}

fn main() -> ExitCode {
    let prog = env::args().next().unwrap_or_default();
    let args: Vec<String> = env::args().skip(1).collect();
    let is_update_alias = prog.ends_with("kyokai-update") || prog.ends_with("kuokai-update");
    let res = if is_update_alias {
        cmd_update()
    } else {
        match args.first().map(|s| s.as_str()) {
            Some("limine-sync") => cmd_limine_sync(),
            Some("check-boot") => cmd_check_boot(),
            Some("rank-mirrors") => cmd_rank_mirrors(),
            Some("update") => cmd_update(),
            Some("clean") => cmd_clean(
                args.iter().any(|a| a == "--auto"),
                args.iter().any(|a| a == "--deep"),
            ),
            Some("export") => cmd_export(args.get(1).map(|s| s.as_str())),
            Some("restore") => cmd_restore(args.get(1).map(|s| s.as_str())),
            Some("repo-enable") => cmd_repo_enable(),
            Some("snapshot-list") => cmd_snapshot_list(),
            Some("status") => cmd_status(),
            Some("welcome") => cmd_welcome(args.iter().any(|a| a == "--once")),
            Some("welcome-desktop") => cmd_welcome_desktop(),
            _ => {
                println!("KyokaiLinux control utility");
                println!("Usage: kyokai-ctl <update|check-boot|export [file]|restore <file>|repo-enable|welcome [--once]|welcome-desktop|limine-sync|rank-mirrors|clean [--auto|--deep]|snapshot-list|status>");
                Ok(())
            }
        }
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {}", e);
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limine_includes_at_most_two_latest_snapshots() {
        let meta = BootMeta {
            kernel_vmlinuz: "vmlinuz-linux".to_string(),
            kernel_initramfs: "initramfs-linux.img".to_string(),
            root_uuid: "uuid-1".to_string(),
            cpu_ucode: None,
            extra_cmdline: String::new(),
            windows_esp_partuuid: Some("win-1".to_string()),
            timeout_secs: 5,
            enable_snapper: true,
        };
        let snaps = vec![
            SnapshotRef { number: 12, label: "post".to_string() },
            SnapshotRef { number: 11, label: "pre".to_string() },
            SnapshotRef { number: 10, label: "old".to_string() },
        ];
        let conf = render_limine(&meta, &snaps);
        assert!(conf.contains("snapshot #12"));
        assert!(conf.contains("snapshot #11"));
        assert!(!conf.contains("snapshot #10"));
        assert!(conf.contains("subvol=@snapshots/12/snapshot"));
        assert!(conf.contains("efi_chainload"));
    }

    #[test]
    fn df_and_speed_parsers_work() {
        assert_eq!(parse_df_avail_bytes("Avail\n524288000\n"), Some(524_288_000));
        assert_eq!(parse_curl_speed("206 2300000.0"), Some(2_300_000));
        assert_eq!(format_speed(2_097_152), "2.0 MB/s");
    }
}
