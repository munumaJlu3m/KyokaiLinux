#[path = "../storage.rs"]
mod kyokai_storage;

use kyokai_installer::{
    BootMeta, DEFAULT_MIRRORS, KYOKAI_ALIASES, KernelBootEntry, MAX_LIMINE_SNAPSHOTS,
    SnapshotRef, format_latency, is_root, parse_curl_ping_ms, render_limine_conf,
    scan_boot_kernels,
};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const BOOT_META_PATH: &str = "/etc/kyokai/boot.json";
const LIMINE_CONF_PATH: &str = "/boot/limine.conf";
const GITHUB_URL: &str = "https://github.com/munumaJlu3m/KyokaiLinux";
const TELEGRAM_URL: &str = "https://t.me/kyokailinux";
const HANDBOOK_URL: &str = "https://munumajlu3m.github.io/KyokaiLinux/";
const DISCORD_INFO: &str = "https://github.com/munumaJlu3m/KyokaiLinux#community (invite soon)";
const MIN_BOOT_FREE_BYTES: u64 = 60 * 1024 * 1024;
const KYOKAI_REPO_DB: &str = "https://munumajlu3m.github.io/KyokaiLinux/repo/x86_64/kyokai.db";
const ARCH_NEWS_URL: &str = "https://archlinux.org/feeds/news/";
const KYOKAI_RELEASE_BASE: &str =
    "https://github.com/munumaJlu3m/KyokaiLinux/releases/latest/download";
const MANAGED_HASHES_PATH: &str = "/var/lib/kyokai/managed-hashes.txt";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

fn out_str(s: &str) {
    let mut stdout = io::stdout().lock();
    if let Err(e) = stdout.write_all(s.as_bytes()) {
        if e.kind() == io::ErrorKind::BrokenPipe {
            std::process::exit(0);
        }
        let _ = writeln!(io::stderr(), "stdout error: {}", e);
        std::process::exit(1);
    }
}

macro_rules! outln {
    () => {
        out_str("\n")
    };
    ($($arg:tt)*) => {{
        let mut s = format!($($arg)*);
        s.push('\n');
        out_str(&s);
    }};
}

fn match_snapshot_kernel(snap_dir: &Path, kernels: &[KernelBootEntry]) -> Option<KernelBootEntry> {
    let mod_dir = snap_dir.join("usr/lib/modules");
    let Ok(entries) = fs::read_dir(mod_dir) else {
        return None;
    };
    let mut mods = Vec::new();
    for entry in entries.flatten() {
        mods.push(entry.file_name().to_string_lossy().to_lowercase());
    }
    for k in kernels {
        let key = match k.name.as_str() {
            "linux-cachyos" => "cachyos",
            "linux-kyokai-gaming" => "kyokai-gaming",
            "linux-zen" => "zen",
            "linux-lts" => "lts",
            "linux" => "arch",
            other => other,
        };
        if mods.iter().any(|m| m.contains(key)) {
            return Some(k.clone());
        }
    }
    None
}

fn latest_snapshots(
    root_dir: &Path,
    limit: usize,
    kernels: &[KernelBootEntry],
) -> Vec<SnapshotRef> {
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
        let matched = match_snapshot_kernel(&snap_path, kernels);
        found.push(SnapshotRef {
            number: num,
            label: if label.is_empty() {
                "snapshot".to_string()
            } else {
                label
            },
            kernel_vmlinuz: matched.as_ref().map(|k| k.vmlinuz.clone()),
            kernel_initramfs: matched.map(|k| k.initramfs),
        });
    }
    found.sort_by_key(|s| std::cmp::Reverse(s.number));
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

fn parse_rss_titles(xml: &str, max_items: usize) -> Vec<String> {
    let mut titles = Vec::new();
    let mut rest = xml;
    while let Some(item_start) = rest.find("<item>") {
        let after = &rest[item_start + 6..];
        let Some(item_end) = after.find("</item>") else {
            break;
        };
        let block = &after[..item_end];
        if let Some(t) = extract_xml_tag(block, "title") {
            let clean = t
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&#39;", "'")
                .replace("&quot;", "\"");
            titles.push(clean.trim().to_string());
            if titles.len() >= max_items {
                break;
            }
        }
        rest = &after[item_end + 7..];
    }
    titles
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
    outln!();
    outln!("  KyokaiLinux  ::  btrfs zstd:3  ::  limine");
    outln!();
    outln!("  Handbook  :: {}", HANDBOOK_URL);
    outln!("  GitHub    :: {}", GITHUB_URL);
    outln!("  Telegram  :: {}", TELEGRAM_URL);
    outln!("  Discord   :: {}", DISCORD_INFO);
    outln!();
    outln!("  Commands:");
    outln!("    kyokai-status              btrfs, /boot, zram, timers");
    outln!("    kyokai-doctor              full 3-5yr health & disk check");
    outln!("    kyokai-clean [--deep]      prune cache, logs, Trash");
    outln!("    kyokai-export [file]       save native + foreign packages");
    outln!("    kyokai-restore <file>      restore package list");
    outln!("    kyokai-rollback <num>      promote snapper snapshot to @");
    outln!("    kyokai-boot-repair         rebuild UEFI entry & limine.conf");
    outln!("    kyokai-news                check Arch news for manual fixes");
    outln!("    kyokai-mirrors             pick top 5 fastest mirrors");
    outln!("    kyokai-limine              scan kernels + 1-2 snapshots");
    outln!("    kyokai-balance             smart balance (only <20% free)");
    outln!("    kyokai-nodatacow <dir>     disable CoW for VMs/DBs/torrents");
    outln!("    kyokai-storage [status|token|pack|unpack] local Wi-Fi storage & transfer");
    outln!("    kyokai-screenshot [region] capture screen to clipboard");
    outln!("    kyokai-update [--check]    update kyokai-* & configs from GitHub");
    outln!();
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

fn copy_if_changed(src: &Path, dst: &Path) -> Result<bool, String> {
    let src_bytes = fs::read(src).map_err(|e| format!("Failed to read {}: {}", src.display(), e))?;
    if fs::read(dst).ok().as_deref() == Some(src_bytes.as_slice()) {
        return Ok(false);
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {}", parent.display(), e))?;
    }
    let tmp = dst.with_extension("kyokai-tmp");
    fs::write(&tmp, src_bytes).map_err(|e| format!("Failed to write {}: {}", tmp.display(), e))?;
    fs::rename(&tmp, dst).map_err(|e| format!("Failed to replace {}: {}", dst.display(), e))?;
    Ok(true)
}

fn sync_limine_binary(force_bios_install: bool) -> Result<(), String> {
    if !is_root() {
        return Ok(());
    }
    if Path::new("/sys/firmware/efi/fw_platform_size").exists() {
        let src = Path::new("/usr/share/limine/BOOTX64.EFI");
        if !src.is_file() {
            return Ok(());
        }
        let shared = Path::new("/boot/EFI/kyokai/BOOTX64.EFI");
        let fallback = Path::new("/boot/EFI/BOOT/BOOTX64.EFI");
        let dst = if shared.exists() {
            shared
        } else if fallback.exists() {
            fallback
        } else {
            return Ok(());
        };
        if copy_if_changed(src, dst)? {
            println!("Updated Limine UEFI binary: {}", dst.display());
        }
    } else {
        let src = Path::new("/usr/share/limine/limine-bios.sys");
        if !src.is_file() {
            return Ok(());
        }
        let dst = Path::new("/boot/limine/limine-bios.sys");
        let changed = copy_if_changed(src, dst)?;
        if changed {
            println!("Updated Limine BIOS sys file: {}", dst.display());
        }
        if (changed || force_bios_install)
            && let Ok(out) = Command::new("findmnt")
                .args(["-n", "-o", "SOURCE", "/boot"])
                .output()
        {
            let boot_part = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if boot_part.starts_with("/dev/")
                && let Ok(pk_out) = Command::new("lsblk")
                    .args(["-n", "-o", "PKNAME", &boot_part])
                    .output()
            {
                let pk = String::from_utf8_lossy(&pk_out.stdout).trim().to_string();
                if !pk.is_empty() {
                    let disk = format!("/dev/{}", pk);
                    let status = Command::new("limine")
                        .args(["bios-install", &disk])
                        .status()
                        .map_err(|e| format!("Failed to run limine bios-install: {}", e))?;
                    if !status.success() {
                        return Err(format!("limine bios-install failed on {}", disk));
                    }
                    println!("Reinstalled Limine BIOS stage on {}", disk);
                }
            }
        }
    }
    Ok(())
}

fn cmd_limine_sync() -> Result<(), String> {
    let raw = fs::read_to_string(BOOT_META_PATH)
        .map_err(|e| format!("Failed to read {}: {}", BOOT_META_PATH, e))?;
    let meta: BootMeta = serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to parse {}: {}", BOOT_META_PATH, e))?;
    let _ = sync_limine_binary(false).map_err(|e| {
        eprintln!("warning: {}", e);
        e
    });
    let kernels = scan_boot_kernels(Path::new("/boot"));
    let snaps = if meta.enable_snapper {
        latest_snapshots(Path::new("/.snapshots"), MAX_LIMINE_SNAPSHOTS, &kernels)
    } else {
        Vec::new()
    };
    let conf = render_limine_conf(&meta, &kernels, &snaps);
    let tmp = "/boot/.limine.conf.tmp";
    fs::write(tmp, conf).map_err(|e| format!("Failed to write {}: {}", tmp, e))?;
    fs::rename(tmp, LIMINE_CONF_PATH)
        .map_err(|e| format!("Failed to move into {}: {}", LIMINE_CONF_PATH, e))?;
    println!(
        "Synced {} ({} kernel(s), {} snapshot(s), RAM rescue shell)",
        LIMINE_CONF_PATH,
        kernels.len().max(1),
        snaps.len()
    );
    Ok(())
}

fn parse_partition_number(path: &str) -> Option<u32> {
    let digits_rev: String = path
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits_rev.is_empty() {
        return None;
    }
    let digits: String = digits_rev.chars().rev().collect();
    digits.parse::<u32>().ok()
}

fn parse_kyokai_efi_bootnums(output: &str) -> Vec<String> {
    let mut nums = Vec::new();
    for line in output.lines() {
        let Some(rest) = line.strip_prefix("Boot") else {
            continue;
        };
        if rest.len() < 4 || !rest[..4].chars().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        let num = &rest[..4];
        let after = rest[4..].strip_prefix('*').unwrap_or(&rest[4..]);
        if !after.starts_with(char::is_whitespace) {
            continue;
        }
        let label = after.trim_start().split('\t').next().unwrap_or("").trim();
        if label.eq_ignore_ascii_case("Kyokai") {
            nums.push(num.to_string());
        }
    }
    nums
}

fn cmd_boot_repair() -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-boot-repair".to_string());
    }
    if Path::new("/sys/firmware/efi/fw_platform_size").exists() {
        let out = Command::new("findmnt")
            .args(["-n", "-o", "SOURCE", "/boot"])
            .output()
            .map_err(|e| format!("findmnt failed: {}", e))?;
        let boot_part = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if boot_part.starts_with("/dev/") {
            let pk = Command::new("lsblk")
                .args(["-n", "-o", "PKNAME", &boot_part])
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default();
            if !pk.is_empty() {
                if let Ok(listing) = Command::new("efibootmgr").output() {
                    let text = String::from_utf8_lossy(&listing.stdout);
                    for bootnum in parse_kyokai_efi_bootnums(&text) {
                        let _ = Command::new("efibootmgr")
                            .args(["-b", &bootnum, "-B"])
                            .status();
                        println!("Removed existing UEFI entry Boot{} (Kyokai)", bootnum);
                    }
                }
                let disk = format!("/dev/{}", pk);
                let part_num = parse_partition_number(&boot_part).unwrap_or(1).to_string();
                let loader = if Path::new("/boot/EFI/kyokai/BOOTX64.EFI").exists() {
                    "\\EFI\\kyokai\\BOOTX64.EFI"
                } else {
                    "\\EFI\\BOOT\\BOOTX64.EFI"
                };
                let status = Command::new("efibootmgr")
                    .args([
                        "--create",
                        "--disk",
                        &disk,
                        "--part",
                        &part_num,
                        "--label",
                        "Kyokai",
                        "--loader",
                        loader,
                        "--unicode",
                    ])
                    .status()
                    .map_err(|e| format!("efibootmgr failed: {}", e))?;
                if status.success() {
                    println!("Recreated UEFI entry 'Kyokai' on {} part {}", disk, part_num);
                } else {
                    eprintln!("Warning: efibootmgr returned non-zero status");
                }
            }
        }
    } else {
        println!("Legacy BIOS system detected; skipping efibootmgr.");
        if let Err(e) = sync_limine_binary(true) {
            eprintln!("Warning: {}", e);
        }
    }
    cmd_limine_sync()
}

fn cmd_check_news() -> Result<(), String> {
    let out = Command::new("curl")
        .args(["-fsSL", "--max-time", "10", ARCH_NEWS_URL])
        .output()
        .map_err(|e| format!("Failed to run curl: {}", e))?;
    if !out.status.success() {
        return Err("Could not reach archlinux.org news feed".to_string());
    }
    let xml = String::from_utf8_lossy(&out.stdout);
    let titles = parse_rss_titles(&xml, 8);
    if titles.is_empty() {
        println!("No news items parsed.");
        return Ok(());
    }
    println!("Recent Arch Linux news:");
    for t in titles {
        let lower = t.to_lowercase();
        if lower.contains("manual intervention") || lower.contains("action required") {
            println!("  [ACTION] {}", t);
        } else {
            println!("  - {}", t);
        }
    }
    Ok(())
}

fn cmd_nodatacow(path_arg: Option<&str>) -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-nodatacow <directory>".to_string());
    }
    let dir = path_arg.ok_or_else(|| "Usage: sudo kyokai-nodatacow <directory>".to_string())?;
    let p = Path::new(dir);
    fs::create_dir_all(p).map_err(|e| format!("Failed to create {}: {}", dir, e))?;
    let status = Command::new("chattr")
        .args(["+C", dir])
        .status()
        .map_err(|e| format!("Failed to run chattr: {}", e))?;
    if !status.success() {
        return Err(format!("chattr +C failed on {}", dir));
    }
    println!("Enabled nodatacow (+C) on {} (applies to newly created files).", dir);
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

fn parse_btrfs_unallocated_pct(usage_output: &str) -> Option<f64> {
    let mut size_b = None::<f64>;
    let mut unalloc_b = None::<f64>;
    for line in usage_output.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Device size:") {
            size_b = rest.split_whitespace().next()?.parse::<f64>().ok();
        } else if let Some(rest) = trimmed.strip_prefix("Device unallocated:") {
            unalloc_b = rest.split_whitespace().next()?.parse::<f64>().ok();
        }
    }
    let (s, u) = (size_b?, unalloc_b?);
    if s <= 0.0 {
        return None;
    }
    Some((u / s) * 100.0)
}

fn cmd_balance_smart() -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-balance".to_string());
    }
    let out = Command::new("btrfs")
        .args(["filesystem", "usage", "-b", "/"])
        .output()
        .map_err(|e| format!("Failed to run btrfs usage: {}", e))?;
    if !out.status.success() {
        return Err("btrfs filesystem usage failed".to_string());
    }
    let pct = parse_btrfs_unallocated_pct(&String::from_utf8_lossy(&out.stdout)).unwrap_or(100.0);
    if pct >= 20.0 {
        println!(
            "Skipping balance: unallocated space is {:.1}% (>= 20%).",
            pct
        );
        return Ok(());
    }
    println!(
        "Unallocated space is {:.1}% (< 20%); running light filtered balance...",
        pct
    );
    let status = Command::new("btrfs")
        .args(["balance", "start", "-dusage=15", "-musage=10", "/"])
        .status()
        .map_err(|e| format!("Failed to run btrfs balance: {}", e))?;
    if !status.success() {
        return Err("btrfs balance failed".to_string());
    }
    Ok(())
}

fn cmd_rank_mirrors() -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-mirrors".to_string());
    }
    let mut candidates = Vec::new();
    if let Ok(raw) = fs::read_to_string("/etc/pacman.d/mirrorlist") {
        for m in kyokai_installer::extract_mirrors_from_mirrorlist(&raw) {
            if !candidates.contains(&m) {
                candidates.push(m);
            }
        }
    }
    for m in DEFAULT_MIRRORS {
        let s = (*m).to_string();
        if !candidates.contains(&s) {
            candidates.push(s);
        }
    }
    candidates.truncate(24);
    let handles: Vec<_> = candidates
        .into_iter()
        .map(|m| {
            thread::spawn(move || {
                let core_url =
                    m.replace("$repo", "core").replace("$arch", "x86_64") + "/core.db";
                let out = Command::new("curl")
                    .args([
                        "-sL",
                        "-I",
                        "--max-time",
                        "3",
                        "--connect-timeout",
                        "2",
                        "-o",
                        "/dev/null",
                        "-w",
                        "%{http_code} %{time_starttransfer}",
                        &core_url,
                    ])
                    .output()
                    .ok()?;
                if out.status.success()
                    && let Some(ms) = parse_curl_ping_ms(&String::from_utf8_lossy(&out.stdout))
                {
                    return Some((ms, m));
                }
                let extra_url =
                    m.replace("$repo", "extra").replace("$arch", "x86_64") + "/extra.db";
                let fallback = Command::new("curl")
                    .args([
                        "-sL",
                        "-r",
                        "0-1023",
                        "--max-time",
                        "3",
                        "--connect-timeout",
                        "2",
                        "-o",
                        "/dev/null",
                        "-w",
                        "%{http_code} %{time_starttransfer}",
                        &extra_url,
                    ])
                    .output()
                    .ok()?;
                if !fallback.status.success() {
                    return None;
                }
                let ms = parse_curl_ping_ms(&String::from_utf8_lossy(&fallback.stdout))?;
                Some((ms, m))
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
    ranked.sort_by_key(|a| a.0);
    ranked.truncate(5);
    let mut out = String::new();
    for (ms, url) in &ranked {
        println!("  {} :: {}", format_latency(*ms), url);
        out.push_str(&format!("Server = {}\n", url));
    }
    let tmp = "/etc/pacman.d/.mirrorlist.kyokai-tmp";
    fs::write(tmp, out).map_err(|e| format!("Failed to write {}: {}", tmp, e))?;
    fs::rename(tmp, "/etc/pacman.d/mirrorlist")
        .map_err(|e| format!("Failed to replace mirrorlist: {}", e))?;
    println!("Updated /etc/pacman.d/mirrorlist with top {} mirrors.", ranked.len());
    Ok(())
}

fn collect_pacnew_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if ft.is_dir() {
            collect_pacnew_files(&path, found);
        } else if name.ends_with(".pacnew") {
            found.push(path);
        }
    }
}

fn is_critical_pacnew(path: &Path) -> bool {
    let s = path.to_string_lossy();
    s.contains("/etc/passwd")
        || s.contains("/etc/group")
        || s.contains("/etc/shadow")
        || s.contains("/etc/pam.d/")
        || s.contains("/etc/pacman.conf")
        || s.contains("/etc/mkinitcpio.conf")
}

fn prune_old_user_dirs() {
    let Ok(users) = fs::read_dir("/home") else {
        return;
    };
    for entry in users.flatten() {
        for sub in [".cache/thumbnails", ".local/share/Trash/files"] {
            let dir = entry.path().join(sub);
            if dir.is_dir() {
                let _ = Command::new("find")
                    .args([&dir.to_string_lossy(), "-type", "f", "-mtime", "+30", "-delete"])
                    .status();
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

fn confirm_yes(prompt: &str) -> bool {
    print!("{} [y/N]: ", prompt);
    let _ = io::stdout().flush();
    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        return false;
    }
    matches!(line.trim().to_lowercase().as_str(), "y" | "yes")
}

fn cmd_clean(auto: bool, deep: bool, assume_yes: bool) -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-clean".to_string());
    }
    println!("KyokaiLinux maintenance starting...");
    let keep = if deep { "-rk1" } else { "-rk2" };
    let _ = Command::new("paccache").args([keep]).status();
    let _ = Command::new("paccache").args(["-ruk0"]).status();
    let _ = Command::new("journalctl")
        .args(["--vacuum-size=128M", "--vacuum-time=2weeks"])
        .status();
    prune_old_user_dirs();
    if auto {
        let _ = cmd_export(Some("/var/lib/kyokai/packages-latest.txt"));
    }
    let orphans = list_orphans();
    if deep {
        let proceed = if assume_yes {
            true
        } else {
            if !orphans.is_empty() {
                println!("Orphans to remove ({}): {}", orphans.len(), orphans.join(" "));
            }
            println!("Dev caches to remove: ~/.cache/{{pip,npm,yay,paru/clone}} + unused flatpaks");
            confirm_yes("Proceed with deep cleanup?")
        };
        if proceed {
            if let Ok(users) = fs::read_dir("/home") {
                for entry in users.flatten() {
                    for sub in [".cache/pip", ".cache/npm", ".cache/yay", ".cache/paru/clone"] {
                        let dir = entry.path().join(sub);
                        if dir.is_dir() {
                            let _ = fs::remove_dir_all(&dir);
                        }
                    }
                }
            }
            if Path::new("/usr/bin/flatpak").exists() {
                let mut fargs = vec!["uninstall", "--unused"];
                if assume_yes {
                    fargs.push("-y");
                }
                let _ = Command::new("flatpak").args(&fargs).status();
            }
            if !orphans.is_empty() {
                let mut args = vec!["-Rns"];
                if assume_yes {
                    args.push("--noconfirm");
                }
                args.extend(orphans.iter().map(|s| s.as_str()));
                let _ = Command::new("pacman").args(&args).status();
            }
        } else {
            println!("Deep cleanup skipped.");
        }
    }
    if !auto {
        if orphans.is_empty() {
            println!("No orphan packages found.");
        } else if !deep {
            println!("Orphan packages ({}): {}", orphans.len(), orphans.join(" "));
            println!("Remove with: sudo kyokai-clean --deep");
        }
        let mut pacnew = Vec::new();
        collect_pacnew_files(Path::new("/etc"), &mut pacnew);
        if !pacnew.is_empty() {
            println!(".pacnew files ({}):", pacnew.len());
            for p in &pacnew {
                let tag = if is_critical_pacnew(p) { " [CRITICAL]" } else { "" };
                println!("  {}{}", p.display(), tag);
            }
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
    let mut native: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    native.sort();
    native.dedup();
    fs::write(&out_path, native.join("\n") + "\n")
        .map_err(|e| format!("Failed to write {}: {}", out_path.display(), e))?;
    println!("Exported {} native packages to {}", native.len(), out_path.display());
    if let Ok(fout) = Command::new("pacman").args(["-Qqem"]).output() {
        let mut foreign: Vec<String> = String::from_utf8_lossy(&fout.stdout)
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        foreign.sort();
        foreign.dedup();
        if !foreign.is_empty() {
            let fpath = out_path.with_file_name("packages-foreign.txt");
            if fs::write(&fpath, foreign.join("\n") + "\n").is_ok() {
                println!(
                    "Exported {} AUR/foreign packages to {}",
                    foreign.len(),
                    fpath.display()
                );
            }
        }
    }
    Ok(())
}

fn cmd_restore(path_arg: Option<&str>) -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-restore <file>".to_string());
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

fn find_btrfs_root_device() -> Option<String> {
    for mount in ["/", "/run/kyokai-ro", "/home", "/var/log", "/.snapshots"] {
        if !Path::new(mount).exists() {
            continue;
        }
        let Ok(out) = Command::new("findmnt")
            .args(["-n", "-o", "SOURCE", mount])
            .output()
        else {
            continue;
        };
        let raw_src = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let dev = raw_src.split('[').next().unwrap_or(&raw_src).to_string();
        if dev.starts_with("/dev/") {
            return Some(dev);
        }
    }
    None
}

fn list_module_dirs(mod_dir: &Path) -> std::collections::BTreeSet<String> {
    let mut set = std::collections::BTreeSet::new();
    let Ok(rd) = fs::read_dir(mod_dir) else {
        return set;
    };
    for e in rd.flatten() {
        if let Ok(meta) = e.metadata()
            && meta.is_dir()
        {
            set.insert(e.file_name().to_string_lossy().to_string());
        }
    }
    set
}

fn is_subvol_mounted(mountinfo: &str, name: &str) -> bool {
    let needle_eq = format!("subvol=/{}", name);
    let needle_plain = format!("subvol={}", name);
    mountinfo.lines().any(|line| {
        line.split([',', ' '])
            .any(|tok| tok == needle_eq || tok == needle_plain)
    })
}

fn prune_old_broken_subvols(top_mnt: &Path, keep: usize) {
    let Ok(entries) = fs::read_dir(top_mnt) else {
        return;
    };
    let mountinfo = fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let mut broken: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("@.broken-") && !is_subvol_mounted(&mountinfo, &name) {
                Some((name, e.path()))
            } else {
                None
            }
        })
        .collect();
    broken.sort_by(|a, b| a.0.cmp(&b.0));
    while broken.len() > keep {
        let (_, old) = broken.remove(0);
        println!("Pruning old backup subvolume {}", old.display());
        let _ = Command::new("btrfs")
            .args(["subvolume", "delete", &old.to_string_lossy()])
            .status();
    }
}

fn format_module_mismatch_warning(
    snap_mods: &std::collections::BTreeSet<String>,
    live_mods: &std::collections::BTreeSet<String>,
) -> Option<String> {
    if snap_mods.is_empty() || live_mods.is_empty() || snap_mods == live_mods {
        return None;
    }
    let s_list: Vec<&str> = snap_mods.iter().map(String::as_str).collect();
    let l_list: Vec<&str> = live_mods.iter().map(String::as_str).collect();
    Some(format!(
        "WARNING: /boot is FAT32 and not snapshotted.\n  Snapshot modules : {}\n  Current modules  : {}\n  If reboot fails to load modules, boot live USB, mount @ and /boot, then run:\n    arch-chroot /mnt pacman -S <kernel-pkg> && arch-chroot /mnt mkinitcpio -P && arch-chroot /mnt kyokai-limine",
        s_list.join(", "),
        l_list.join(", ")
    ))
}

fn cmd_rollback(num_str: Option<&str>) -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-rollback <snapshot-number>".to_string());
    }
    let num: u64 = num_str
        .ok_or_else(|| "Usage: sudo kyokai-rollback <snapshot-number>".to_string())?
        .parse()
        .map_err(|_| "Snapshot number must be a positive integer".to_string())?;
    let snap_src = format!("/.snapshots/{}/snapshot", num);
    if !Path::new(&snap_src).is_dir() {
        return Err(format!("Snapshot {} not found at {}", num, snap_src));
    }
    let root_dev =
        find_btrfs_root_device().ok_or_else(|| "Could not detect Btrfs root block device".to_string())?;
    let snap_mods = list_module_dirs(Path::new(&snap_src).join("usr/lib/modules").as_path());
    let live_mods = list_module_dirs(Path::new("/usr/lib/modules"));
    let mismatch_warn = format_module_mismatch_warning(&snap_mods, &live_mods);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mnt = PathBuf::from("/tmp/kyokai-rollback-top");
    fs::create_dir_all(&mnt).map_err(|e| format!("mkdir failed: {}", e))?;
    let mounted = Command::new("mount")
        .args(["-o", "subvolid=5", &root_dev])
        .arg(&mnt)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !mounted {
        let _ = fs::remove_dir(&mnt);
        return Err("Failed to mount Btrfs top-level subvolume".to_string());
    }
    let old_root = mnt.join("@");
    let backup_root = mnt.join(format!("@.broken-{}", ts));
    let target_snap = mnt.join(format!("@snapshots/{}/snapshot", num));
    let res = (|| -> Result<(), String> {
        if !target_snap.is_dir() {
            return Err("Snapshot subvolume missing inside top-level mount".to_string());
        }
        fs::rename(&old_root, &backup_root)
            .map_err(|e| format!("Failed to move @ to backup: {}", e))?;
        let ok = Command::new("btrfs")
            .args([
                "subvolume",
                "snapshot",
                &target_snap.to_string_lossy(),
                &old_root.to_string_lossy(),
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            let _ = fs::rename(&backup_root, &old_root);
            return Err("Failed to create writable snapshot for @".to_string());
        }
        prune_old_broken_subvols(&mnt, 2);
        Ok(())
    })();
    let _ = Command::new("umount").arg(&mnt).status();
    let _ = fs::remove_dir(&mnt);
    res?;
    println!(
        "Promoted snapshot #{} to @ (previous @ kept at @.broken-{}, max 2 kept). Reboot now.",
        num, ts
    );
    if let Some(warn) = mismatch_warn {
        eprintln!("{}", warn);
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
        return Err("Kyokai repo DB is not hosted on GitHub Pages yet (published in CI artifacts as out/repo/**); use kyokai-update for configs.".to_string());
    }
    let conf = fs::read_to_string("/etc/pacman.conf")
        .map_err(|e| format!("Failed to read /etc/pacman.conf: {}", e))?;
    if conf.lines().any(|l| l.trim() == "[kyokai]") {
        println!("[kyokai] is already enabled.");
        return Ok(());
    }
    let updated = format!(
        "{}\n[kyokai]\nSigLevel = Required DatabaseOptional\nServer = https://munumajlu3m.github.io/KyokaiLinux/repo/$arch\n",
        conf.trim_end()
    );
    fs::write("/etc/pacman.conf", updated)
        .map_err(|e| format!("Failed to write /etc/pacman.conf: {}", e))?;
    println!("Enabled [kyokai] repository in /etc/pacman.conf (SigLevel = Required DatabaseOptional).");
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

fn service_state(name: &str) -> String {
    Command::new("systemctl")
        .args(["is-active", name])
        .output()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if s.is_empty() { "unknown".to_string() } else { s }
        })
        .unwrap_or_else(|_| "unknown".to_string())
}

fn nftables_state() -> String {
    if is_root() {
        let loaded = Command::new("nft")
            .args(["list", "table", "inet", "filter"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        return if loaded {
            "active (inet filter loaded)".to_string()
        } else {
            "inactive (no inet filter table)".to_string()
        };
    }
    let enabled = Command::new("systemctl")
        .args(["is-enabled", "nftables"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    if enabled == "enabled" {
        "enabled (oneshot; run sudo to verify rules)".to_string()
    } else {
        enabled
    }
}

fn boot_is_readable() -> bool {
    fs::read_dir("/boot").is_ok()
}

fn du_size(path: &Path) -> Option<String> {
    if !path.exists() {
        return None;
    }
    let out = Command::new("du")
        .args(["-sh", &path.to_string_lossy()])
        .output()
        .ok()?;
    Some(
        String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()?
            .to_string(),
    )
}

fn count_broken_symlinks(dir: &Path) -> usize {
    if !dir.is_dir() {
        return 0;
    }
    Command::new("find")
        .args([&dir.to_string_lossy(), "-xtype", "l"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count()
        })
        .unwrap_or(0)
}

fn parse_btrfs_device_errors(output: &str) -> u64 {
    let mut total = 0u64;
    for line in output.lines() {
        if let Some(last) = line.split_whitespace().last()
            && let Ok(n) = last.parse::<u64>()
        {
            total += n;
        }
    }
    total
}

fn cmd_status() -> Result<(), String> {
    outln!("KyokaiLinux status");
    outln!("──────────────────");
    let _ = Command::new("findmnt")
        .args(["-o", "TARGET,FSTYPE,OPTIONS", "/"])
        .status();
    if let Some(avail) = boot_free_bytes() {
        outln!("/boot free :: {} MiB", avail / (1024 * 1024));
    }
    let _ = Command::new("swapon").args(["--show"]).status();
    let orphans = list_orphans();
    outln!("Orphans    :: {}", orphans.len());
    let mut pacnew = Vec::new();
    collect_pacnew_files(Path::new("/etc"), &mut pacnew);
    outln!(".pacnew    :: {}", pacnew.len());
    for p in &pacnew {
        let tag = if is_critical_pacnew(p) { " [CRITICAL]" } else { "" };
        outln!("  {}{}", p.display(), tag);
    }
    if let Ok(out) = Command::new("systemctl")
        .args(["--failed", "--no-legend", "--plain"])
        .output()
    {
        let units: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.split_whitespace().next().unwrap_or("").to_string())
            .collect();
        outln!(
            "Failed     :: {}",
            if units.is_empty() {
                "0".to_string()
            } else {
                units.join(", ")
            }
        );
    }
    for svc in [
        "earlyoom",
        "ananicy-cpp",
        "systemd-oomd",
        "systemd-timesyncd",
    ] {
        outln!("{:<18}:: {}", svc, service_state(svc));
    }
    outln!("{:<18}:: {}", "nftables", nftables_state());
    let _ = Command::new("systemctl")
        .args(["list-timers", "--no-pager", "kyokai-*", "fstrim.timer"])
        .status();
    Ok(())
}

fn check_keyring_age_days() -> Option<u64> {
    let entries = fs::read_dir("/var/lib/pacman/local").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("archlinux-keyring-") {
            let desc = entry.path().join("desc");
            let meta = fs::metadata(desc).ok()?;
            let mtime = meta.modified().ok()?;
            let age = SystemTime::now().duration_since(mtime).ok()?;
            return Some(age.as_secs() / 86400);
        }
    }
    None
}

fn cmd_doctor() -> Result<(), String> {
    outln!("KyokaiLinux doctor ({})", CURRENT_VERSION);
    outln!("──────────────────────────");
    let boot_readable = boot_is_readable();
    let kernels = if boot_readable {
        scan_boot_kernels(Path::new("/boot"))
    } else {
        Vec::new()
    };
    outln!(
        "Kernels    :: {}",
        if !boot_readable {
            "(run with sudo to inspect /boot)".to_string()
        } else if kernels.is_empty() {
            "none found in /boot".to_string()
        } else {
            kernels
                .iter()
                .map(|k| k.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        }
    );
    if let Some(avail) = boot_free_bytes() {
        let mib = avail / (1024 * 1024);
        let mark = if mib < 60 { "WARN" } else { "OK" };
        outln!("/boot      :: {} MiB free [{}]", mib, mark);
    }
    let early = service_state("earlyoom");
    let oomd = service_state("systemd-oomd");
    let oom_mark = if early == "active" && oomd == "active" {
        "WARN (two OOM killers)"
    } else {
        "OK"
    };
    outln!("OOM guard  :: earlyoom={} systemd-oomd={} [{}]", early, oomd, oom_mark);
    outln!("NTP clock  :: systemd-timesyncd={}", service_state("systemd-timesyncd"));
    outln!("Firewall   :: nftables={}", nftables_state());
    if Path::new("/etc/snapper/configs/root").exists() {
        outln!(
            "Snapper    :: snapper-cleanup.timer={}",
            service_state("snapper-cleanup.timer")
        );
    }
    if Path::new("/sys/firmware/efi/fw_platform_size").exists()
        && let Ok(out) = Command::new("efibootmgr").output()
    {
        let txt = String::from_utf8_lossy(&out.stdout);
        let mark = if txt.contains("Kyokai") { "OK" } else { "WARN (run kyokai-boot-repair)" };
        outln!("UEFI entry :: {}", mark);
    }
    if let Some(days) = check_keyring_age_days() {
        let mark = if days > 90 { "WARN (>90d, run sudo pacman -Sy archlinux-keyring && sudo pacman -Syu)" } else { "OK" };
        outln!("Keyring    :: {} days old [{}]", days, mark);
    }
    if let Ok(out) = Command::new("btrfs")
        .args(["filesystem", "usage", "-b", "/"])
        .output()
        && let Some(pct) = parse_btrfs_unallocated_pct(&String::from_utf8_lossy(&out.stdout))
    {
        let mark = if pct < 15.0 { "WARN" } else { "OK" };
        outln!("Btrfs free :: {:.1}% unallocated [{}]", pct, mark);
    }
    if let Ok(out) = Command::new("btrfs").args(["device", "stats", "/"]).output()
        && out.status.success()
    {
        let errs = parse_btrfs_device_errors(&String::from_utf8_lossy(&out.stdout));
        let mark = if errs > 0 { "WARN (check drive/cable)" } else { "OK" };
        outln!("Btrfs errs :: {} [{}]", errs, mark);
    }
    if let Ok(out) = Command::new("btrfs").args(["scrub", "status", "/"]).output() {
        let txt = String::from_utf8_lossy(&out.stdout);
        let summary = txt
            .lines()
            .find(|l| l.contains("Scrub started") || l.contains("no stats available"))
            .unwrap_or("unknown")
            .trim();
        outln!("Last scrub :: {}", summary);
    }
    if let Some(root_dev) = find_btrfs_root_device()
        && let Ok(pk) = Command::new("lsblk").args(["-n", "-o", "PKNAME", &root_dev]).output()
    {
        let parent = String::from_utf8_lossy(&pk.stdout).trim().to_string();
        if !parent.is_empty()
            && let Ok(smart) = Command::new("smartctl")
                .args(["-H", &format!("/dev/{}", parent)])
                .output()
        {
            let txt = String::from_utf8_lossy(&smart.stdout);
            if let Some(line) = txt.lines().find(|l| l.contains("overall-health")) {
                outln!("SMART      :: {}", line.trim());
            }
        }
    }
    for (lbl, path) in [
        ("/var/log", PathBuf::from("/var/log")),
        ("@pkg cache", PathBuf::from("/var/cache/pacman/pkg")),
    ] {
        if let Some(sz) = du_size(&path) {
            outln!("{:<11}:: {}", lbl, sz);
        }
    }
    if let Some(home) = env::var_os("HOME") {
        let h = PathBuf::from(home);
        for (lbl, rel) in [
            ("~/.cache", ".cache"),
            ("mesa cache", ".cache/mesa_shader_cache"),
            ("nvidia gl", ".cache/nvidia/GLCache"),
            ("steam shd", ".local/share/Steam/steamapps/shadercache"),
        ] {
            if let Some(sz) = du_size(&h.join(rel)) {
                outln!("{:<11}:: {}", lbl, sz);
            }
        }
        outln!("Broken ln  :: /etc={} ~/.config={}", count_broken_symlinks(Path::new("/etc")), count_broken_symlinks(&h.join(".config")));
    }
    let mut pacnew = Vec::new();
    collect_pacnew_files(Path::new("/etc"), &mut pacnew);
    let crit = pacnew.iter().filter(|p| is_critical_pacnew(p)).count();
    outln!(".pacnew    :: {} ({} critical)", pacnew.len(), crit);
    outln!("Orphans    :: {}", list_orphans().len());
    outln!(
        "Limine     :: {}",
        if !boot_readable {
            "(run with sudo to inspect /boot)"
        } else if Path::new(LIMINE_CONF_PATH).exists() {
            "present"
        } else {
            "MISSING"
        }
    );
    Ok(())
}

fn backup_configs_before_update(targets: &[(&str, &str)]) {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup_dir = PathBuf::from(format!("/var/lib/kyokai/backup-{}", ts));
    if fs::create_dir_all(&backup_dir).is_err() {
        return;
    }
    for (_, dst) in targets {
        let p = Path::new(dst);
        if p.is_file() {
            let safe = dst.trim_start_matches('/').replace('/', "_");
            let _ = fs::copy(p, backup_dir.join(safe));
        }
    }
    if let Ok(entries) = fs::read_dir("/var/lib/kyokai") {
        let mut dirs: Vec<PathBuf> = entries
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with("backup-") { Some(e.path()) } else { None }
            })
            .collect();
        dirs.sort();
        while dirs.len() > 3 {
            let old = dirs.remove(0);
            let _ = fs::remove_dir_all(old);
        }
    }
}

fn ensure_cli_symlinks() {
    for (alias, _) in KYOKAI_ALIASES {
        let link = PathBuf::from(format!("/usr/local/bin/{}", alias));
        let _ = fs::remove_file(&link);
        #[cfg(unix)]
        {
            let _ = std::os::unix::fs::symlink("/usr/local/bin/kyokai-ctl", &link);
        }
    }
}

fn select_fastfetch_profile(cols: u16, lines: u16) -> &'static str {
    if cols < 76 || lines < 22 {
        "small"
    } else if cols < 105 || lines < 30 {
        "medium"
    } else {
        "large"
    }
}

fn user_fastfetch_config_path() -> Option<PathBuf> {
    if let Some(xdg) = env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        let p = PathBuf::from(xdg).join("fastfetch/config.jsonc");
        if p.is_file() {
            return Some(p);
        }
    }
    let home = env::var_os("HOME")?;
    let p = PathBuf::from(home).join(".config/fastfetch/config.jsonc");
    if p.is_file() { Some(p) } else { None }
}

fn cmd_fastfetch(extra_args: &[String]) -> Result<(), String> {
    let cfg = if let Some(user_cfg) = user_fastfetch_config_path() {
        user_cfg.to_string_lossy().to_string()
    } else {
        let (cols, lines) = crossterm::terminal::size().unwrap_or_else(|_| {
            let c = env::var("COLUMNS")
                .ok()
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(80);
            let l = env::var("LINES")
                .ok()
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(24);
            (c, l)
        });
        let profile = select_fastfetch_profile(cols, lines);
        let candidate = format!("/etc/fastfetch/config-{}.jsonc", profile);
        if Path::new(&candidate).exists() {
            candidate
        } else {
            "/etc/fastfetch/config.jsonc".to_string()
        }
    };
    let status = Command::new("fastfetch")
        .args(["-c", &cfg])
        .args(extra_args)
        .status()
        .map_err(|e| format!("Failed to run fastfetch: {}", e))?;
    if !status.success() {
        return Err("fastfetch exited with non-zero status".to_string());
    }
    Ok(())
}

fn unit_service_user(unit_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(unit_path).ok()?;
    for line in raw.lines() {
        if let Some(u) = line.trim().strip_prefix("User=") {
            let trimmed = u.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn parse_sha256_manifest(raw: &str, file_name: &str) -> Option<String> {
    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        let clean_name = name.trim_start_matches('*').trim_start_matches("./");
        if clean_name == file_name
            && hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn sha256_of_file(path: &Path) -> Result<String, String> {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .map_err(|e| format!("Failed to run sha256sum: {}", e))?;
    if !out.status.success() {
        return Err(format!("sha256sum failed on {}", path.display()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let hash = text
        .split_whitespace()
        .next()
        .ok_or_else(|| format!("Unexpected sha256sum output for {}", path.display()))?;
    Ok(hash.to_ascii_lowercase())
}

fn load_managed_hashes(path: &Path) -> std::collections::BTreeMap<String, String> {
    let mut map = std::collections::BTreeMap::new();
    let Ok(raw) = fs::read_to_string(path) else {
        return map;
    };
    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(hash), Some(dst)) = (parts.next(), parts.next())
            && hash.len() == 64
        {
            map.insert(dst.to_string(), hash.to_ascii_lowercase());
        }
    }
    map
}

fn save_managed_hashes(
    path: &Path,
    map: &std::collections::BTreeMap<String, String>,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {}", parent.display(), e))?;
    }
    let mut out = String::new();
    for (dst, hash) in map {
        out.push_str(&format!("{}  {}\n", hash, dst));
    }
    fs::write(path, out).map_err(|e| format!("Failed to write {}: {}", path.display(), e))
}

fn is_legacy_user_config(dst: &str) -> bool {
    matches!(
        dst,
        "/etc/nftables.conf"
            | "/etc/default/earlyoom"
            | "/etc/NetworkManager/conf.d/30-kyokai-mac-rand.conf"
            | "/etc/iwd/main.conf"
    )
}

fn curl_download(url: &str, dst: &Path) -> Result<(), String> {
    let status = Command::new("curl")
        .args(["-fsSL", "--max-time", "30", "-o"])
        .arg(dst)
        .arg(url)
        .status()
        .map_err(|e| format!("Failed to run curl: {}", e))?;
    if !status.success() {
        return Err(format!("Download failed: {}", url));
    }
    Ok(())
}

fn cmd_update(check_only: bool) -> Result<(), String> {
    let owned_by_pacman = Command::new("pacman")
        .args(["-Qq", "kyokai-core"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if owned_by_pacman {
        return Err("kyokai-core is managed by pacman. Run 'sudo pacman -Syu' instead of kyokai-update.".to_string());
    }
    if check_only {
        let out = Command::new("curl")
            .args([
                "-fsSL",
                "--max-time",
                "10",
                &format!("{}/kyokai-version.txt", KYOKAI_RELEASE_BASE),
            ])
            .output()
            .map_err(|e| format!("Failed to run curl: {}", e))?;
        if !out.status.success() {
            return Err("Could not reach GitHub releases".to_string());
        }
        let remote = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if remote == CURRENT_VERSION {
            outln!("KyokaiLinux is up to date ({}).", CURRENT_VERSION);
        } else {
            outln!(
                "Update available: {} -> {} (run: sudo kyokai-update)",
                CURRENT_VERSION,
                remote
            );
        }
        return Ok(());
    }
    if !is_root() {
        return Err("Run as root: sudo kyokai-update".to_string());
    }
    let targets = [
        ("system/os-release", "/usr/share/kyokai/os-release"),
        ("system/fastfetch/config.jsonc", "/etc/fastfetch/config.jsonc"),
        ("system/fastfetch/config-small.jsonc", "/etc/fastfetch/config-small.jsonc"),
        ("system/fastfetch/config-medium.jsonc", "/etc/fastfetch/config-medium.jsonc"),
        ("system/fastfetch/config-large.jsonc", "/etc/fastfetch/config-large.jsonc"),
        ("system/fastfetch/kyokai-fastfetch.sh", "/etc/profile.d/kyokai-fastfetch.sh"),
        ("system/fastfetch/logo.txt", "/etc/kyokai/logo.txt"),
        ("system/fastfetch/logo-small.txt", "/etc/kyokai/logo-small.txt"),
        ("system/fastfetch/logo-medium.txt", "/etc/kyokai/logo-medium.txt"),
        ("system/fastfetch/logo-large.txt", "/etc/kyokai/logo-large.txt"),
        ("system/initcpio/install/btrfs-ro-overlay", "/etc/initcpio/install/btrfs-ro-overlay"),
        ("system/initcpio/hooks/btrfs-ro-overlay", "/etc/initcpio/hooks/btrfs-ro-overlay"),
        ("system/pacman.d/hooks/80-kyokai-bootspace.hook", "/etc/pacman.d/hooks/80-kyokai-bootspace.hook"),
        ("system/pacman.d/hooks/99-kyokai-limine.hook", "/etc/pacman.d/hooks/99-kyokai-limine.hook"),
        ("system/pacman.d/hooks/95-kyokai-paccache.hook", "/etc/pacman.d/hooks/95-kyokai-paccache.hook"),
        ("system/pacman.d/hooks/96-kyokai-os-release.hook", "/etc/pacman.d/hooks/96-kyokai-os-release.hook"),
        ("system/sysctl.d/99-kyokai.conf", "/etc/sysctl.d/99-kyokai.conf"),
        ("system/systemd/zram-generator.conf", "/etc/systemd/zram-generator.conf"),
        ("system/systemd/journald.conf.d/00-kyokai.conf", "/etc/systemd/journald.conf.d/00-kyokai.conf"),
        ("system/systemd/coredump.conf.d/00-kyokai.conf", "/etc/systemd/coredump.conf.d/00-kyokai.conf"),
        ("system/systemd/logind.conf.d/00-kyokai.conf", "/etc/systemd/logind.conf.d/00-kyokai.conf"),
        ("system/systemd/system.conf.d/00-kyokai.conf", "/etc/systemd/system.conf.d/00-kyokai.conf"),
        ("system/tmpfiles.d/kyokai.conf", "/etc/tmpfiles.d/kyokai.conf"),
        ("system/udev/rules.d/60-kyokai-io.rules", "/etc/udev/rules.d/60-kyokai-io.rules"),
        ("system/nftables.conf", "/etc/nftables.conf"),
        ("system/NetworkManager/conf.d/30-kyokai-mac-rand.conf", "/etc/NetworkManager/conf.d/30-kyokai-mac-rand.conf"),
        ("system/iwd/main.conf", "/etc/iwd/main.conf"),
        ("system/default/earlyoom", "/etc/default/earlyoom"),
        ("system/systemd/timers/kyokai-btrfs-scrub.service", "/etc/systemd/system/kyokai-btrfs-scrub.service"),
        ("system/systemd/timers/kyokai-btrfs-scrub.timer", "/etc/systemd/system/kyokai-btrfs-scrub.timer"),
        ("system/systemd/timers/kyokai-btrfs-balance.service", "/etc/systemd/system/kyokai-btrfs-balance.service"),
        ("system/systemd/timers/kyokai-btrfs-balance.timer", "/etc/systemd/system/kyokai-btrfs-balance.timer"),
        ("system/systemd/timers/kyokai-cleanup.service", "/etc/systemd/system/kyokai-cleanup.service"),
        ("system/systemd/timers/kyokai-cleanup.timer", "/etc/systemd/system/kyokai-cleanup.timer"),
    ];
    let stage = PathBuf::from(format!("/tmp/kyokai-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage).map_err(|e| format!("Failed to create {}: {}", stage.display(), e))?;
    let res = (|| -> Result<(), String> {
        let ver_path = stage.join("kyokai-version.txt");
        let man_path = stage.join("kyokai-update-manifest.sha256");
        let ctl_path = stage.join("kyokai-ctl");
        let cfg_arc = stage.join("kyokai-configs.tar.gz");
        let cfg_dir = stage.join("cfg");
        curl_download(&format!("{}/kyokai-version.txt", KYOKAI_RELEASE_BASE), &ver_path)?;
        let remote_ver = fs::read_to_string(&ver_path)
            .map_err(|e| format!("Failed to read version: {}", e))?
            .trim()
            .to_string();
        println!(
            "Updating KyokaiLinux {} -> {} from GitHub Releases (HTTPS + SHA-256)...",
            CURRENT_VERSION, remote_ver
        );
        curl_download(
            &format!("{}/kyokai-update-manifest.sha256", KYOKAI_RELEASE_BASE),
            &man_path,
        )?;
        let manifest = fs::read_to_string(&man_path)
            .map_err(|e| format!("Failed to read manifest: {}", e))?;
        let exp_ctl = parse_sha256_manifest(&manifest, "kyokai-ctl")
            .ok_or_else(|| "Manifest missing kyokai-ctl checksum".to_string())?;
        let exp_cfg = parse_sha256_manifest(&manifest, "kyokai-configs.tar.gz")
            .ok_or_else(|| "Manifest missing kyokai-configs.tar.gz checksum".to_string())?;
        curl_download(&format!("{}/kyokai-ctl", KYOKAI_RELEASE_BASE), &ctl_path)?;
        curl_download(
            &format!("{}/kyokai-configs.tar.gz", KYOKAI_RELEASE_BASE),
            &cfg_arc,
        )?;
        let got_ctl = sha256_of_file(&ctl_path)?;
        if !kyokai_storage::constant_time_eq(&got_ctl, &exp_ctl) {
            return Err("Checksum mismatch for kyokai-ctl; aborting without changes".to_string());
        }
        let got_cfg = sha256_of_file(&cfg_arc)?;
        if !kyokai_storage::constant_time_eq(&got_cfg, &exp_cfg) {
            return Err("Checksum mismatch for kyokai-configs.tar.gz; aborting without changes".to_string());
        }
        let list_out = Command::new("tar")
            .args(["-tzf"])
            .arg(&cfg_arc)
            .output()
            .map_err(|e| format!("Failed to inspect config archive: {}", e))?;
        if !list_out.status.success() {
            return Err("Invalid kyokai-configs.tar.gz archive".to_string());
        }
        kyokai_storage::validate_archive_entries(&String::from_utf8_lossy(&list_out.stdout))?;
        fs::create_dir_all(&cfg_dir)
            .map_err(|e| format!("Failed to create {}: {}", cfg_dir.display(), e))?;
        let ex_ok = Command::new("tar")
            .args(["--no-same-owner", "-xzf"])
            .arg(&cfg_arc)
            .arg("-C")
            .arg(&cfg_dir)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ex_ok {
            return Err("Failed to extract kyokai-configs.tar.gz".to_string());
        }
        let mut backup_list: Vec<(&str, &str)> = targets.to_vec();
        backup_list.push(("kyokai-ctl", "/usr/local/bin/kyokai-ctl"));
        backup_configs_before_update(&backup_list);
        let hashes_path = Path::new(MANAGED_HASHES_PATH);
        let has_prev_hashes = hashes_path.exists();
        let mut prev_hashes = load_managed_hashes(hashes_path);
        let mut updated = 0usize;
        let mut unchanged = 0usize;
        let mut preserved = 0usize;
        let mut nftables_changed = false;
        let mut earlyoom_changed = false;
        let mut os_release_changed = false;
        for (rel, dst) in targets {
            let src = cfg_dir.join(rel);
            if !src.is_file() {
                continue;
            }
            let new_hash = sha256_of_file(&src)?;
            let dst_path = Path::new(dst);
            if let Some(parent) = dst_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if !dst_path.exists() {
                let tmp = format!("{}.kyokai-tmp", dst);
                fs::copy(&src, &tmp)
                    .map_err(|e| format!("Failed to write {}: {}", tmp, e))?;
                fs::rename(&tmp, dst)
                    .map_err(|e| format!("Failed to install {}: {}", dst, e))?;
                prev_hashes.insert(dst.to_string(), new_hash);
                updated += 1;
                if dst == "/usr/share/kyokai/os-release" {
                    os_release_changed = true;
                }
                continue;
            }
            let cur_hash = sha256_of_file(dst_path)?;
            if cur_hash == new_hash {
                prev_hashes.insert(dst.to_string(), new_hash);
                unchanged += 1;
                continue;
            }
            let safe_overwrite = match prev_hashes.get(dst) {
                Some(old_h) => old_h == &cur_hash,
                None => !has_prev_hashes && !is_legacy_user_config(dst),
            };
            if safe_overwrite {
                let tmp = format!("{}.kyokai-tmp", dst);
                fs::copy(&src, &tmp)
                    .map_err(|e| format!("Failed to write {}: {}", tmp, e))?;
                fs::rename(&tmp, dst)
                    .map_err(|e| format!("Failed to replace {}: {}", dst, e))?;
                prev_hashes.insert(dst.to_string(), new_hash);
                updated += 1;
                if dst == "/etc/nftables.conf" {
                    nftables_changed = true;
                } else if dst == "/etc/default/earlyoom" {
                    earlyoom_changed = true;
                } else if dst == "/usr/share/kyokai/os-release" {
                    os_release_changed = true;
                }
            } else {
                let new_path = format!("{}.kyokainew", dst);
                let _ = fs::copy(&src, &new_path);
                println!(
                    "  preserved local edits: {} (upstream saved as {})",
                    dst, new_path
                );
                preserved += 1;
            }
        }
        let _ = save_managed_hashes(hashes_path, &prev_hashes);
        if Path::new("/etc/pacman.d/hooks/99-kyokai-limine.hook").exists() {
            let _ = fs::remove_file("/etc/pacman.d/hooks/90-kyokai-limine.hook");
        }
        let ctl_tmp = "/usr/local/bin/.kyokai-ctl.new";
        fs::copy(&ctl_path, ctl_tmp)
            .map_err(|e| format!("Failed to copy new kyokai-ctl: {}", e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(ctl_tmp, fs::Permissions::from_mode(0o755));
        }
        fs::rename(ctl_tmp, "/usr/local/bin/kyokai-ctl")
            .map_err(|e| format!("Failed to replace /usr/local/bin/kyokai-ctl: {}", e))?;
        if os_release_changed {
            let _ = fs::copy("/usr/share/kyokai/os-release", "/usr/lib/os-release");
        }
        ensure_cli_symlinks();
        let _ = Command::new("systemctl").args(["daemon-reload"]).status();
        let _ = Command::new("sysctl").args(["--system"]).status();
        let _ = Command::new("systemd-tmpfiles").args(["--create"]).status();
        let _ = Command::new("udevadm").args(["control", "--reload"]).status();
        if nftables_changed && service_state("nftables") == "active" {
            let _ = Command::new("nft").args(["-f", "/etc/nftables.conf"]).status();
        }
        if earlyoom_changed && service_state("earlyoom") == "active" {
            let _ = Command::new("systemctl")
                .args(["restart", "earlyoom.service"])
                .status();
        }
        if Path::new(BOOT_META_PATH).exists() {
            let _ = Command::new("/usr/local/bin/kyokai-ctl")
                .arg("limine-sync")
                .status();
        }
        println!(
            "Updated KyokaiLinux to {}: kyokai-ctl replaced, {} config(s) updated, {} unchanged, {} preserved as .kyokainew (backup in /var/lib/kyokai/).",
            remote_ver, updated, unchanged, preserved
        );
        Ok(())
    })();
    let _ = fs::remove_dir_all(&stage);
    res
}

fn cmd_storage(args: &[String]) -> Result<(), String> {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("status");
    let mut dir = PathBuf::from(kyokai_storage::DEFAULT_STORAGE_DIR);
    let mut port = kyokai_storage::DEFAULT_STORAGE_PORT;
    let mut positional: Vec<String> = Vec::new();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--dir"
            && let Some(v) = args.get(i + 1)
        {
            dir = PathBuf::from(v);
            i += 2;
            continue;
        }
        if args[i] == "--port"
            && let Some(v) = args.get(i + 1)
            && let Ok(p) = v.parse::<u16>()
        {
            port = p;
            i += 2;
            continue;
        }
        positional.push(args[i].clone());
        i += 1;
    }
    match sub {
        "status" => {
            out_str(&kyokai_storage::status_text(&dir, port));
            Ok(())
        }
        "path" => {
            outln!("{}", dir.display());
            Ok(())
        }
        "token" => {
            let tok = kyokai_storage::load_or_create_token(&dir)?;
            outln!("{}", tok);
            Ok(())
        }
        "serve" => kyokai_storage::serve(&dir, port),
        "pack" | "export" => {
            let out_path = positional.first().map(Path::new);
            let report = kyokai_storage::pack_storage(&dir, out_path)?;
            out_str(&report);
            Ok(())
        }
        "unpack" | "import" => {
            let Some(archive) = positional.first() else {
                return Err("Usage: kyokai-storage unpack <archive.tar.zst> [--dir <path>]".to_string());
            };
            let report = kyokai_storage::unpack_storage(Path::new(archive), &dir)?;
            out_str(&report);
            Ok(())
        }
        "enable" | "start" | "disable" | "stop" => {
            if !is_root() {
                return Err(format!("Run as root: sudo kyokai-storage {}", sub));
            }
            let unit_path = Path::new("/etc/systemd/system").join(kyokai_storage::STORAGE_SERVICE);
            if (sub == "enable" || sub == "start") && !unit_path.exists() {
                return Err(format!(
                    "{} is missing at {}; firewall left unchanged",
                    kyokai_storage::STORAGE_SERVICE,
                    unit_path.display()
                ));
            }
            let mut opened_fw = false;
            if sub == "enable" || sub == "start" {
                let existed = dir.exists();
                fs::create_dir_all(&dir)
                    .map_err(|e| format!("Failed to create {}: {}", dir.display(), e))?;
                if !existed
                    && let Some(owner) = unit_service_user(&unit_path)
                {
                    let _ = Command::new("chown")
                        .args([&format!("{}:{}", owner, owner)])
                        .arg(&dir)
                        .status();
                }
                if let Some(owner) = unit_service_user(&unit_path) {
                    let home_dir = PathBuf::from(format!("/home/{}", owner));
                    let link_path = home_dir.join("Storage");
                    if home_dir.is_dir() && !link_path.exists() {
                        #[cfg(unix)]
                        {
                            let _ = std::os::unix::fs::symlink(&dir, &link_path);
                            let _ = Command::new("chown")
                                .args(["-h", &format!("{}:{}", owner, owner)])
                                .arg(&link_path)
                                .status();
                        }
                    }
                }
                let _ = kyokai_storage::load_or_create_token(&dir);
                opened_fw = kyokai_storage::update_nftables_rule(true);
            } else if sub == "disable" {
                kyokai_storage::update_nftables_rule(false);
            }
            let action = match sub {
                "enable" => vec!["enable", "--now", kyokai_storage::STORAGE_SERVICE],
                "disable" => vec!["disable", "--now", kyokai_storage::STORAGE_SERVICE],
                "start" => vec!["start", kyokai_storage::STORAGE_SERVICE],
                _ => vec!["stop", kyokai_storage::STORAGE_SERVICE],
            };
            let ok = Command::new("systemctl")
                .args(&action)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ok {
                if opened_fw && sub == "enable" {
                    let _ = kyokai_storage::update_nftables_rule(false);
                }
                return Err(format!(
                    "systemctl {} failed (is {} installed?)",
                    action.join(" "),
                    kyokai_storage::STORAGE_SERVICE
                ));
            }
            out_str(&kyokai_storage::status_text(&dir, port));
            Ok(())
        }
        _ => Err("Usage: kyokai-storage [status|path|token|pack|unpack|enable|disable|start|stop|serve]".to_string()),
    }
}

fn cmd_screenshot(args: &[String]) -> Result<(), String> {
    let region = args.iter().any(|a| a == "region" || a == "--region" || a == "-s");
    let png = if env::var_os("WAYLAND_DISPLAY").is_some() {
        let out = if region {
            let slurp = Command::new("slurp")
                .output()
                .map_err(|e| format!("Failed to run slurp: {}", e))?;
            if !slurp.status.success() {
                return Ok(());
            }
            let geom = String::from_utf8_lossy(&slurp.stdout).trim().to_string();
            if geom.is_empty() {
                return Ok(());
            }
            Command::new("grim")
                .args(["-g", &geom, "-"])
                .output()
                .map_err(|e| format!("Failed to run grim: {}", e))?
        } else {
            Command::new("grim")
                .arg("-")
                .output()
                .map_err(|e| format!("Failed to run grim: {}", e))?
        };
        if !out.status.success() {
            return Err("grim failed".to_string());
        }
        let mut child = Command::new("wl-copy")
            .args(["--type", "image/png"])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to run wl-copy: {}", e))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(&out.stdout)
                .map_err(|e| format!("Failed to write clipboard: {}", e))?;
        }
        let ok = child.wait().map(|s| s.success()).unwrap_or(false);
        if !ok {
            return Err("wl-copy failed".to_string());
        }
        out.stdout.len()
    } else if env::var_os("DISPLAY").is_some() {
        let mut margs = Vec::new();
        if region {
            margs.push("-s");
        }
        let out = Command::new("maim")
            .args(&margs)
            .output()
            .map_err(|e| format!("Failed to run maim: {}", e))?;
        if !out.status.success() {
            return Ok(());
        }
        let mut child = Command::new("xclip")
            .args(["-selection", "clipboard", "-t", "image/png"])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to run xclip: {}", e))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(&out.stdout)
                .map_err(|e| format!("Failed to write clipboard: {}", e))?;
        }
        let ok = child.wait().map(|s| s.success()).unwrap_or(false);
        if !ok {
            return Err("xclip failed".to_string());
        }
        out.stdout.len()
    } else {
        return Err("No active Wayland or X11 display".to_string());
    };
    if png > 0 {
        let _ = Command::new("notify-send")
            .args(["-t", "2000", "KyokaiLinux", "Screenshot copied to clipboard"])
            .output();
    }
    Ok(())
}

fn resolve_command<'a>(prog: &str, args: &'a [String]) -> (Option<&'a str>, &'a [String]) {
    let base = Path::new(prog)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    for (alias, cmd) in KYOKAI_ALIASES {
        if base == *alias {
            return (Some(cmd), args);
        }
    }
    if let Some(first) = args.first() {
        (Some(first.as_str()), &args[1..])
    } else {
        (None, args)
    }
}

fn main() -> ExitCode {
    let prog = env::args().next().unwrap_or_default();
    let args: Vec<String> = env::args().skip(1).collect();
    let (cmd, rest) = resolve_command(&prog, &args);
    let res = match cmd {
        Some("limine-sync") => cmd_limine_sync(),
        Some("boot-repair") => cmd_boot_repair(),
        Some("check-news") => cmd_check_news(),
        Some("check-boot") => cmd_check_boot(),
        Some("balance-smart") => cmd_balance_smart(),
        Some("nodatacow") => cmd_nodatacow(rest.first().map(|s| s.as_str())),
        Some("rank-mirrors") => cmd_rank_mirrors(),
        Some("update") => cmd_update(rest.iter().any(|a| a == "--check")),
        Some("clean") => cmd_clean(
            rest.iter().any(|a| a == "--auto"),
            rest.iter().any(|a| a == "--deep"),
            rest.iter().any(|a| a == "--yes" || a == "-y"),
        ),
        Some("export") => cmd_export(rest.first().map(|s| s.as_str())),
        Some("restore") => cmd_restore(rest.first().map(|s| s.as_str())),
        Some("rollback") => cmd_rollback(rest.first().map(|s| s.as_str())),
        Some("repo-enable") => cmd_repo_enable(),
        Some("snapshot-list") => cmd_snapshot_list(),
        Some("status") => cmd_status(),
        Some("doctor") => cmd_doctor(),
        Some("welcome") => cmd_welcome(rest.iter().any(|a| a == "--once")),
        Some("welcome-desktop") => cmd_welcome_desktop(),
        Some("fastfetch") => cmd_fastfetch(rest),
        Some("storage") => cmd_storage(rest),
        Some("screenshot") => cmd_screenshot(rest),
        _ => {
            outln!("KyokaiLinux control utility {}", CURRENT_VERSION);
            outln!("Commands: kyokai-status | kyokai-doctor | kyokai-clean | kyokai-export | kyokai-restore | kyokai-rollback | kyokai-boot-repair | kyokai-news | kyokai-mirrors | kyokai-limine | kyokai-balance | kyokai-nodatacow | kyokai-storage | kyokai-screenshot | kyokai-update | kyokai-fastfetch | kyokai-welcome");
            Ok(())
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
    fn limine_includes_multi_kernels_ram_rescue_and_matched_snapshots() {
        let meta = BootMeta {
            kernel_vmlinuz: "vmlinuz-linux-cachyos".to_string(),
            kernel_initramfs: "initramfs-linux-cachyos.img".to_string(),
            root_uuid: "uuid-1".to_string(),
            cpu_ucode: None,
            extra_cmdline: String::new(),
            windows_esp_partuuid: Some("win-1".to_string()),
            timeout_secs: 2,
            enable_snapper: true,
        };
        let kernels = vec![
            KernelBootEntry {
                name: "linux-cachyos".to_string(),
                vmlinuz: "vmlinuz-linux-cachyos".to_string(),
                initramfs: "initramfs-linux-cachyos.img".to_string(),
            },
            KernelBootEntry {
                name: "linux-lts".to_string(),
                vmlinuz: "vmlinuz-linux-lts".to_string(),
                initramfs: "initramfs-linux-lts.img".to_string(),
            },
        ];
        let snaps = vec![
            SnapshotRef {
                number: 12,
                label: "post".to_string(),
                kernel_vmlinuz: Some("vmlinuz-linux-lts".to_string()),
                kernel_initramfs: Some("initramfs-linux-lts.img".to_string()),
            },
            SnapshotRef {
                number: 11,
                label: "pre".to_string(),
                kernel_vmlinuz: None,
                kernel_initramfs: None,
            },
            SnapshotRef {
                number: 10,
                label: "old".to_string(),
                kernel_vmlinuz: None,
                kernel_initramfs: None,
            },
        ];
        let conf = render_limine_conf(&meta, &kernels, &snaps);
        assert!(conf.contains("RAM rescue shell"));
        assert!(conf.contains("break=premount"));
        assert!(conf.contains("nowatchdog"));
        assert!(conf.contains("snapshot #12"));
        assert!(conf.contains("snapshot #11"));
        assert!(!conf.contains("snapshot #10"));
        assert!(conf.contains("vmlinuz-linux-lts"));
        assert!(conf.contains(" ro quiet"));
        assert!(conf.contains("efi_chainload"));
    }

    #[test]
    fn parsers_and_aliases_work() {
        assert_eq!(parse_df_avail_bytes("Avail\n524288000\n"), Some(524_288_000));
        assert_eq!(parse_curl_ping_ms("200 0.0423"), Some(42));
        assert_eq!(parse_curl_ping_ms("206 0.0002"), Some(1));
        assert_eq!(parse_curl_ping_ms("404 0.015"), None);
        assert_eq!(format_latency(42), "42 ms");
        assert_eq!(format_latency(0), "<1 ms");
        assert_eq!(kyokai_installer::format_speed(2_097_152), "2.0 MB/s");
        assert_eq!(parse_btrfs_device_errors("[/dev/nvme0n1p2].write_io_errs 0\n[/dev/nvme0n1p2].corruption_errs 2\n"), 2);
        let rss = "<rss><channel><item><title>GRUB manual intervention</title></item></channel></rss>";
        assert_eq!(parse_rss_titles(rss, 5), vec!["GRUB manual intervention"]);
        let args: Vec<String> = vec!["--deep".to_string()];
        let (cmd, rest) = resolve_command("/usr/local/bin/kyokai-clean", &args);
        assert_eq!(cmd, Some("clean"));
        assert_eq!(rest.len(), 1);
        let (typo, _) = resolve_command("/usr/local/bin/kuokai-update", &[]);
        assert_eq!(typo, None);
    }

    #[test]
    fn efi_bootnum_and_fastfetch_profile_helpers_work() {
        let sample = "BootCurrent: 0002\nBootOrder: 0002,0001\nBoot0001* Windows Boot Manager\tHD(1,GPT,aaa)\nBoot0002* Kyokai\tHD(1,GPT,bbb)\nBoot0005  Kyokai\tHD(1,GPT,ccc)\nBoot0009* KyokaiTest\tHD(1,GPT,ddd)\n";
        assert_eq!(parse_kyokai_efi_bootnums(sample), vec!["0002", "0005"]);
        assert_eq!(select_fastfetch_profile(60, 20), "small");
        assert_eq!(select_fastfetch_profile(90, 26), "medium");
        assert_eq!(select_fastfetch_profile(130, 40), "large");
    }

    #[test]
    fn storage_categories_and_path_sanitization_work() {
        assert_eq!(kyokai_storage::file_category(Path::new("photo.JPG"), false), "photos");
        assert_eq!(kyokai_storage::file_category(Path::new("clip.mp4"), false), "videos");
        assert_eq!(kyokai_storage::file_category(Path::new("notes.md"), false), "text");
        assert_eq!(kyokai_storage::file_category(Path::new("track.flac"), false), "audio");
        assert_eq!(kyokai_storage::file_category(Path::new("report.pdf"), false), "docs");
        assert_eq!(kyokai_storage::file_category(Path::new("dir"), true), "folders");
        assert!(kyokai_storage::sanitize_rel_path("../etc/passwd").is_none());
        assert!(kyokai_storage::sanitize_rel_path("a\\b").is_none());
        assert_eq!(
            kyokai_storage::sanitize_rel_path("/photos/trip/1.png"),
            Some(PathBuf::from("photos/trip/1.png"))
        );
        assert!(kyokai_storage::validate_archive_entries("./\n./Photos/\n./Photos/a.png\n").is_ok());
        assert!(kyokai_storage::validate_archive_entries("/etc/passwd\n").is_err());
        assert!(kyokai_storage::validate_archive_entries("./Photos/../../evil\n").is_err());
        assert!(kyokai_storage::validate_archive_entries("./a\\b\n").is_err());
        assert_eq!(kyokai_storage::percent_decode_path("a+b%20c.png"), "a+b c.png");
        assert_eq!(kyokai_storage::percent_decode_query("a+b%2Bc.png"), "a b+c.png");
        assert_eq!(kyokai_storage::mime_type_for(Path::new("x.svg")), "text/plain; charset=utf-8");
        assert!(kyokai_storage::constant_time_eq("abc123", "abc123"));
        assert!(!kyokai_storage::constant_time_eq("abc123", "abc124"));
        assert!(!kyokai_storage::constant_time_eq("abc", "abcd"));
        assert!(kyokai_storage::check_origin_matches_host(Some("http://127.0.0.1:8090"), Some("127.0.0.1:8090"), Some("same-origin")));
        assert!(!kyokai_storage::check_origin_matches_host(Some("http://evil.example"), Some("127.0.0.1:8090"), Some("cross-site")));
        assert!(!kyokai_storage::check_origin_matches_host(None, Some("127.0.0.1:8090"), Some("cross-site")));
        let tmp_dir = std::env::temp_dir().join("kyokai-test-pack-guard");
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).unwrap();
        assert!(kyokai_storage::check_archive_outside_dir(&tmp_dir, &tmp_dir.join("out.tar.zst")).is_err());
        assert!(kyokai_storage::check_archive_outside_dir(&tmp_dir, &std::env::temp_dir().join("out-ok.tar.zst")).is_ok());
        let _ = fs::remove_dir_all(&tmp_dir);
        let nft = "table inet filter {\n    chain input {\n        type filter hook input priority 0; policy drop;\n        ip saddr { 10.0.0.0/8 } ct state established accept\n    }\n}\n";
        let patched = kyokai_installer::patch_nftables_storage_rule(nft, true).unwrap();
        assert!(patched.contains(kyokai_installer::NFT_STORAGE_RULE));
        let removed = kyokai_installer::patch_nftables_storage_rule(&patched, false).unwrap();
        assert!(!removed.contains("8090"));
        assert!(is_subvol_mounted("10 1 0:25 /@.broken-123 / rw - btrfs /dev/vda2 rw,subvol=/@.broken-123", "@.broken-123"));
        assert!(!is_subvol_mounted("10 1 0:25 /@ / rw - btrfs /dev/vda2 rw,subvol=/@", "@.broken-123"));
        let mut s_mods = std::collections::BTreeSet::new();
        s_mods.insert("7.3.9-arch1-1".to_string());
        let mut l_mods = std::collections::BTreeSet::new();
        l_mods.insert("7.3.11-arch1-2".to_string());
        assert!(format_module_mismatch_warning(&s_mods, &l_mods).is_some());
        assert!(format_module_mismatch_warning(&s_mods, &s_mods).is_none());
        let man = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  kyokai-ctl\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  ./kyokai-configs.tar.gz\n";
        assert_eq!(parse_sha256_manifest(man, "kyokai-ctl").as_deref(), Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
        assert_eq!(parse_sha256_manifest(man, "kyokai-configs.tar.gz").as_deref(), Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"));
        assert_eq!(parse_sha256_manifest(man, "missing"), None);
    }
}
