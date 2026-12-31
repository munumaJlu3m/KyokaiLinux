use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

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

const BTRFS_OPTS: &str = "noatime,compress=zstd:3,space_cache=v2,discard=async";
const BOOT_META_PATH: &str = "/etc/kyokai/boot.json";
const LIMINE_CONF_PATH: &str = "/boot/limine.conf";

fn render_limine(meta: &BootMeta) -> String {
    let mut out = String::new();
    out.push_str(&format!("timeout: {}\n", meta.timeout_secs));
    out.push_str("verbose: no\n");
    out.push_str("remember_last_entry: yes\n");
    out.push_str("interface_branding: Kyōkai [境界]\n");
    out.push_str("interface_branding_colour: 4\n");
    out.push_str("term_palette: 0a0b10;a83b4a;6fa388;c29b59;687086;8c7a9b;6f97a3;cfd6e6\n");
    out.push_str("term_background: 0a0b10\n");
    out.push_str("term_foreground: cfd6e6\n\n");
    let mut cmdline = format!(
        "root=UUID={} rootflags=subvol=@,{} rw quiet loglevel=3",
        meta.root_uuid, BTRFS_OPTS
    );
    if !meta.extra_cmdline.trim().is_empty() {
        cmdline.push(' ');
        cmdline.push_str(meta.extra_cmdline.trim());
    }
    out.push_str("/Kyōkai [境界]\n");
    out.push_str("    protocol: linux\n");
    out.push_str(&format!("    path: boot():/{}\n", meta.kernel_vmlinuz));
    if let Some(ucode) = &meta.cpu_ucode {
        out.push_str(&format!("    module_path: boot():/{}\n", ucode));
    }
    out.push_str(&format!("    module_path: boot():/{}\n", meta.kernel_initramfs));
    out.push_str(&format!("    cmdline: {}\n", cmdline));
    out.push_str("\n/Kyōkai [境界] (recovery)\n");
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

fn cmd_limine_sync() -> Result<(), String> {
    let raw = fs::read_to_string(BOOT_META_PATH)
        .map_err(|e| format!("Failed to read {}: {}", BOOT_META_PATH, e))?;
    let meta: BootMeta = serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to parse {}: {}", BOOT_META_PATH, e))?;
    let conf = render_limine(&meta);
    let tmp = "/boot/.limine.conf.tmp";
    fs::write(tmp, conf).map_err(|e| format!("Failed to write {}: {}", tmp, e))?;
    fs::rename(tmp, LIMINE_CONF_PATH)
        .map_err(|e| format!("Failed to move into {}: {}", LIMINE_CONF_PATH, e))?;
    println!("Synced {} for Kyōkai [境界]", LIMINE_CONF_PATH);
    Ok(())
}

fn cmd_clean(auto: bool) -> Result<(), String> {
    println!("Kyōkai [境界] maintenance starting...");
    let _ = Command::new("paccache").args(["-rk2"]).status();
    let _ = Command::new("paccache").args(["-ruk0"]).status();
    let _ = Command::new("journalctl")
        .args(["--vacuum-size=128M", "--vacuum-time=2weeks"])
        .status();
    if !auto {
        if let Ok(out) = Command::new("pacman").args(["-Qtdq"]).output() {
            let list = String::from_utf8_lossy(&out.stdout);
            let orphans: Vec<&str> = list.lines().filter(|l| !l.trim().is_empty()).collect();
            if orphans.is_empty() {
                println!("No orphan packages found.");
            } else {
                println!("Orphan packages ({}): {}", orphans.len(), orphans.join(" "));
                println!("Remove with: sudo pacman -Rns $(pacman -Qtdq)");
            }
        }
        let _ = Command::new("btrfs").args(["filesystem", "df", "/"]).status();
    }
    println!("Maintenance complete.");
    Ok(())
}

fn cmd_snapshot_list() -> Result<(), String> {
    if !Path::new("/etc/snapper/configs/root").exists() {
        println!("Snapper is not enabled on this installation.");
        return Ok(());
    }
    let status = Command::new("snapper")
        .args(["-c", "root", "list"])
        .status()
        .map_err(|e| format!("Failed to run snapper: {}", e))?;
    if !status.success() {
        return Err("snapper list returned non-zero status".to_string());
    }
    Ok(())
}

fn cmd_status() -> Result<(), String> {
    println!("Kyōkai [境界] system status");
    println!("────────────────────────────");
    let _ = Command::new("findmnt")
        .args(["-o", "TARGET,FSTYPE,OPTIONS", "/"])
        .status();
    let _ = Command::new("swapon").args(["--show"]).status();
    let _ = Command::new("systemctl")
        .args([
            "list-timers",
            "--no-pager",
            "kyokai-*",
            "paccache.timer",
            "fstrim.timer",
        ])
        .status();
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let res = match args.first().map(|s| s.as_str()) {
        Some("limine-sync") => cmd_limine_sync(),
        Some("clean") => cmd_clean(args.iter().any(|a| a == "--auto")),
        Some("snapshot-list") => cmd_snapshot_list(),
        Some("status") => cmd_status(),
        _ => {
            println!("Kyōkai [境界] control utility");
            println!("Usage: kyokai-ctl <limine-sync|clean [--auto]|snapshot-list|status>");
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
