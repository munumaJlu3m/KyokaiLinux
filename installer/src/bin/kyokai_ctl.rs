use kyokai_installer::{
    BootMeta, DEFAULT_MIRRORS, MAX_LIMINE_SNAPSHOTS, SnapshotRef, format_speed, is_root,
    parse_curl_speed, render_limine_conf, scan_boot_kernels,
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
    println!("    kyokai-update                update configs from GitHub");
    println!("    kyokai-ctl doctor            full system health report");
    println!("    kyokai-ctl status            btrfs, /boot, zram, timers");
    println!("    kyokai-ctl clean [--deep]    prune cache, logs, thumbnails");
    println!("    kyokai-ctl export [file]     save native + foreign packages");
    println!("    kyokai-ctl restore <file>    restore package list");
    println!("    kyokai-ctl rollback <num>    promote snapper snapshot to @");
    println!("    kyokai-ctl rank-mirrors      pick top 5 fastest mirrors");
    println!("    kyokai-ctl limine-sync       scan kernels + 1-2 snapshots");
    println!("    kyokai-ctl welcome           show this screen again");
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
    let kernels = scan_boot_kernels(Path::new("/boot"));
    let snaps = if meta.enable_snapper {
        latest_snapshots(Path::new("/.snapshots"), MAX_LIMINE_SNAPSHOTS)
    } else {
        Vec::new()
    };
    let conf = render_limine_conf(&meta, &kernels, &snaps);
    let tmp = "/boot/.limine.conf.tmp";
    fs::write(tmp, conf).map_err(|e| format!("Failed to write {}: {}", tmp, e))?;
    fs::rename(tmp, LIMINE_CONF_PATH)
        .map_err(|e| format!("Failed to move into {}: {}", LIMINE_CONF_PATH, e))?;
    println!(
        "Synced {} ({} kernel(s), {} snapshot(s))",
        LIMINE_CONF_PATH,
        kernels.len().max(1),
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
        return Err("Run as root: sudo kyokai-ctl balance-smart".to_string());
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
        return Err("Run as root: sudo kyokai-ctl rank-mirrors".to_string());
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
                if out.status.success()
                    && let Some(speed) = parse_curl_speed(&String::from_utf8_lossy(&out.stdout))
                {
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
                if !fallback.status.success() {
                    return None;
                }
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
    ranked.sort_by_key(|a| std::cmp::Reverse(a.0));
    ranked.truncate(5);
    let mut out = String::new();
    for (bps, url) in &ranked {
        println!("  {} :: {}", format_speed(*bps), url);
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
    println!("KyokaiLinux maintenance starting...");
    let keep = if deep { "-rk1" } else { "-rk2" };
    let _ = Command::new("paccache").args([keep]).status();
    let _ = Command::new("paccache").args(["-ruk0"]).status();
    let _ = Command::new("journalctl")
        .args(["--vacuum-size=128M", "--vacuum-time=2weeks"])
        .status();
    prune_old_user_dirs();
    let orphans = list_orphans();
    if deep {
        let proceed = if assume_yes {
            true
        } else {
            if !orphans.is_empty() {
                println!("Orphans to remove ({}): {}", orphans.len(), orphans.join(" "));
            }
            println!("Dev caches to remove: ~/.cache/{{pip,npm,yay,paru/clone}}");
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
            println!("Remove with: sudo kyokai-ctl clean --deep");
        }
        let mut pacnew = Vec::new();
        collect_pacnew_files(Path::new("/etc"), &mut pacnew);
        if !pacnew.is_empty() {
            println!(".pacnew files ({}):", pacnew.len());
            for p in &pacnew {
                println!("  {}", p.display());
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

fn cmd_rollback(num_str: Option<&str>) -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-ctl rollback <snapshot-number>".to_string());
    }
    let num: u64 = num_str
        .ok_or_else(|| "Usage: sudo kyokai-ctl rollback <snapshot-number>".to_string())?
        .parse()
        .map_err(|_| "Snapshot number must be a positive integer".to_string())?;
    let snap_src = format!("/.snapshots/{}/snapshot", num);
    if !Path::new(&snap_src).is_dir() {
        return Err(format!("Snapshot {} not found at {}", num, snap_src));
    }
    let out = Command::new("findmnt")
        .args(["-n", "-o", "SOURCE", "/"])
        .output()
        .map_err(|e| format!("findmnt failed: {}", e))?;
    let raw_src = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let root_dev = raw_src.split('[').next().unwrap_or(&raw_src).to_string();
    if root_dev.is_empty() {
        return Err("Could not detect root block device".to_string());
    }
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
        Ok(())
    })();
    let _ = Command::new("umount").arg(&mnt).status();
    let _ = fs::remove_dir(&mnt);
    res?;
    println!(
        "Promoted snapshot #{} to @ (previous @ kept at @.broken-{}). Reboot now.",
        num, ts
    );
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
        return Err("Kyokai signed repo DB is not published on GitHub Pages yet; use kyokai-update for configs.".to_string());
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
    let mut pacnew = Vec::new();
    collect_pacnew_files(Path::new("/etc"), &mut pacnew);
    println!(".pacnew    :: {}", pacnew.len());
    for p in &pacnew {
        println!("  {}", p.display());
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
        println!("Failed     :: {}", if units.is_empty() { "0".to_string() } else { units.join(", ") });
    }
    for svc in ["earlyoom", "ananicy-cpp", "systemd-oomd"] {
        println!("{:<11}:: {}", svc, service_state(svc));
    }
    let _ = Command::new("systemctl")
        .args([
            "list-timers",
            "--no-pager",
            "kyokai-*",
            "fstrim.timer",
        ])
        .status();
    Ok(())
}

fn cmd_doctor() -> Result<(), String> {
    println!("KyokaiLinux doctor");
    println!("──────────────────");
    let kernels = scan_boot_kernels(Path::new("/boot"));
    println!("Kernels    :: {}", if kernels.is_empty() { "none found in /boot".to_string() } else { kernels.iter().map(|k| k.name.as_str()).collect::<Vec<_>>().join(", ") });
    if let Some(avail) = boot_free_bytes() {
        let mib = avail / (1024 * 1024);
        let mark = if mib < 60 { "WARN" } else { "OK" };
        println!("/boot      :: {} MiB free [{}]", mib, mark);
    }
    let early = service_state("earlyoom");
    let oomd = service_state("systemd-oomd");
    let oom_mark = if early == "active" && oomd == "active" { "WARN (two OOM killers active)" } else { "OK" };
    println!("OOM guard  :: earlyoom={} systemd-oomd={} [{}]", early, oomd, oom_mark);
    if let Ok(out) = Command::new("btrfs").args(["filesystem", "usage", "-b", "/"]).output()
        && let Some(pct) = parse_btrfs_unallocated_pct(&String::from_utf8_lossy(&out.stdout))
    {
        let mark = if pct < 15.0 { "WARN" } else { "OK" };
        println!("Btrfs free :: {:.1}% unallocated [{}]", pct, mark);
    }
    if let Ok(out) = Command::new("du").args(["-sh", "/var/log"]).output() {
        let sz = String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("?").to_string();
        println!("/var/log   :: {}", sz);
    }
    let mut pacnew = Vec::new();
    collect_pacnew_files(Path::new("/etc"), &mut pacnew);
    println!(".pacnew    :: {}", pacnew.len());
    println!("Orphans    :: {}", list_orphans().len());
    if Path::new("/boot/limine.conf").exists() {
        println!("Limine     :: present");
    } else {
        println!("Limine     :: MISSING");
    }
    Ok(())
}

fn cmd_update() -> Result<(), String> {
    if !is_root() {
        return Err("Run as root: sudo kyokai-update".to_string());
    }
    let owned_by_pacman = Command::new("pacman")
        .args(["-Qq", "kyokai-core"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if owned_by_pacman {
        return Err("kyokai-core is managed by pacman. Run 'sudo pacman -Syu' instead of kyokai-update.".to_string());
    }
    let raw_base = "https://raw.githubusercontent.com/munumaJlu3m/KyokaiLinux/main";
    let targets = [
        ("system/fastfetch/config.jsonc", "/etc/fastfetch/config.jsonc"),
        ("system/fastfetch/logo.txt", "/etc/kyokai/logo.txt"),
        ("system/initcpio/install/btrfs-ro-overlay", "/etc/initcpio/install/btrfs-ro-overlay"),
        ("system/initcpio/hooks/btrfs-ro-overlay", "/etc/initcpio/hooks/btrfs-ro-overlay"),
        ("system/pacman.d/hooks/80-kyokai-bootspace.hook", "/etc/pacman.d/hooks/80-kyokai-bootspace.hook"),
        ("system/pacman.d/hooks/90-kyokai-limine.hook", "/etc/pacman.d/hooks/90-kyokai-limine.hook"),
        ("system/pacman.d/hooks/95-kyokai-paccache.hook", "/etc/pacman.d/hooks/95-kyokai-paccache.hook"),
        ("system/sysctl.d/99-kyokai.conf", "/etc/sysctl.d/99-kyokai.conf"),
        ("system/systemd/zram-generator.conf", "/etc/systemd/zram-generator.conf"),
        ("system/systemd/journald.conf.d/00-kyokai.conf", "/etc/systemd/journald.conf.d/00-kyokai.conf"),
        ("system/systemd/coredump.conf.d/00-kyokai.conf", "/etc/systemd/coredump.conf.d/00-kyokai.conf"),
        ("system/systemd/logind.conf.d/00-kyokai.conf", "/etc/systemd/logind.conf.d/00-kyokai.conf"),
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
    println!("Updating KyokaiLinux configs from GitHub main...");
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
            Some("balance-smart") => cmd_balance_smart(),
            Some("rank-mirrors") => cmd_rank_mirrors(),
            Some("update") => cmd_update(),
            Some("clean") => cmd_clean(
                args.iter().any(|a| a == "--auto"),
                args.iter().any(|a| a == "--deep"),
                args.iter().any(|a| a == "--yes" || a == "-y"),
            ),
            Some("export") => cmd_export(args.get(1).map(|s| s.as_str())),
            Some("restore") => cmd_restore(args.get(1).map(|s| s.as_str())),
            Some("rollback") => cmd_rollback(args.get(1).map(|s| s.as_str())),
            Some("repo-enable") => cmd_repo_enable(),
            Some("snapshot-list") => cmd_snapshot_list(),
            Some("status") => cmd_status(),
            Some("doctor") => cmd_doctor(),
            Some("welcome") => cmd_welcome(args.iter().any(|a| a == "--once")),
            Some("welcome-desktop") => cmd_welcome_desktop(),
            _ => {
                println!("KyokaiLinux control utility 1.1.0");
                println!("Usage: kyokai-ctl <update|doctor|status|check-boot|balance-smart|export [file]|restore <file>|rollback <num>|repo-enable|limine-sync|rank-mirrors|clean [--auto|--deep [--yes]]|snapshot-list|welcome [--once]|welcome-desktop>");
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
    fn limine_includes_multi_kernels_and_ro_snapshots() {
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
        let kernels = vec![
            kyokai_installer::KernelBootEntry {
                name: "linux-cachyos".to_string(),
                vmlinuz: "vmlinuz-linux-cachyos".to_string(),
                initramfs: "initramfs-linux-cachyos.img".to_string(),
            },
            kyokai_installer::KernelBootEntry {
                name: "linux-lts".to_string(),
                vmlinuz: "vmlinuz-linux-lts".to_string(),
                initramfs: "initramfs-linux-lts.img".to_string(),
            },
        ];
        let snaps = vec![
            SnapshotRef { number: 12, label: "post".to_string() },
            SnapshotRef { number: 11, label: "pre".to_string() },
            SnapshotRef { number: 10, label: "old".to_string() },
        ];
        let conf = render_limine_conf(&meta, &kernels, &snaps);
        assert!(conf.contains("vmlinuz-linux-cachyos"));
        assert!(conf.contains("vmlinuz-linux-lts"));
        assert!(conf.contains("snapshot #12"));
        assert!(conf.contains("snapshot #11"));
        assert!(!conf.contains("snapshot #10"));
        assert!(conf.contains("subvol=@snapshots/12/snapshot"));
        assert!(conf.contains(" ro quiet"));
        assert!(conf.contains("efi_chainload"));
    }

    #[test]
    fn parsers_work() {
        assert_eq!(parse_df_avail_bytes("Avail\n524288000\n"), Some(524_288_000));
        assert_eq!(parse_curl_speed("206 2300000.0"), Some(2_300_000));
        assert_eq!(format_speed(2_097_152), "2.0 MB/s");
        let usage = "Overall:\n    Device size:\t\t  1000000000\n    Device unallocated:\t  120000000\n";
        let pct = parse_btrfs_unallocated_pct(usage).unwrap();
        assert!((pct - 12.0).abs() < 0.01);
    }
}
