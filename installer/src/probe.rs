use crate::model::{
    DiskInfo, FirmwareMode, FreeSpaceRegion, GpuChoice, GpuInfo, PartitionInfo, SystemProbe,
    WindowsInfo,
};
use serde::Deserialize;
use std::fs;
use std::path::Path;
use std::process::Command;

const GPT_ESP_GUID: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";
const GPT_WIN_BASIC_GUID: &str = "ebd0a0a2-b9e5-4433-87c0-68b6b72699c7";
const GPT_WIN_RECOVERY_GUID: &str = "de94bba4-06d1-4d40-a16a-bfd50179d6ac";
const MIN_FREE_GAP_BYTES: u64 = 1024 * 1024 * 1024;
const ALIGN_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Deserialize)]
struct LsblkOutput {
    blockdevices: Vec<LsblkDevice>,
}

#[derive(Debug, Deserialize)]
struct LsblkDevice {
    path: Option<String>,
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(rename = "type")]
    dev_type: String,
    model: Option<String>,
    tran: Option<String>,
    pttype: Option<String>,
    fstype: Option<String>,
    label: Option<String>,
    parttype: Option<String>,
    mountpoint: Option<String>,
    #[serde(default)]
    ro: bool,
    #[serde(default, rename = "log-sec")]
    log_sec: u64,
    #[serde(default)]
    children: Vec<LsblkDevice>,
}

#[derive(Debug, Deserialize)]
struct SfdiskOutput {
    partitiontable: SfdiskTable,
}

#[derive(Debug, Deserialize)]
struct SfdiskTable {
    label: Option<String>,
    #[serde(default)]
    sectorsize: u64,
    #[serde(default)]
    firstlba: u64,
    #[serde(default)]
    lastlba: u64,
    #[serde(default)]
    partitions: Vec<SfdiskPartition>,
}

#[derive(Debug, Deserialize)]
struct SfdiskPartition {
    node: Option<String>,
    #[serde(default)]
    start: u64,
    #[serde(default)]
    size: u64,
    #[serde(rename = "type")]
    part_type: Option<String>,
}

pub fn detect_firmware() -> FirmwareMode {
    if Path::new("/sys/firmware/efi/fw_platform_size").exists() {
        FirmwareMode::Uefi
    } else {
        FirmwareMode::Bios
    }
}

pub fn detect_cpu_vendor() -> String {
    let raw = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    if raw.contains("GenuineIntel") {
        "intel".to_string()
    } else if raw.contains("AuthenticAMD") {
        "amd".to_string()
    } else {
        "generic".to_string()
    }
}

pub fn detect_total_ram_mib() -> u64 {
    let raw = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:")
            && let Some(kb_str) = rest.split_whitespace().next()
            && let Ok(kb) = kb_str.parse::<u64>()
        {
            return kb / 1024;
        }
    }
    4096
}

pub fn detect_network_online() -> bool {
    let Ok(entries) = fs::read_dir("/sys/class/net") else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "lo" {
            continue;
        }
        let state = fs::read_to_string(entry.path().join("operstate"))
            .unwrap_or_default()
            .trim()
            .to_string();
        if state == "up" {
            return true;
        }
    }
    false
}

pub fn detect_gpus() -> Vec<GpuInfo> {
    let out = Command::new("lspci").args(["-nn"]).output();
    let Ok(output) = out else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    parse_lspci_gpus(&text)
}

pub fn parse_lspci_gpus(text: &str) -> Vec<GpuInfo> {
    let mut gpus = Vec::new();
    for line in text.lines() {
        let lower = line.to_lowercase();
        let is_display = lower.contains("vga compatible controller")
            || lower.contains("3d controller")
            || lower.contains("display controller");
        if !is_display {
            continue;
        }
        let slot = line.split_whitespace().next().unwrap_or("").to_string();
        let name = line
            .split_once(": ")
            .map(|(_, rest)| rest.trim().to_string())
            .unwrap_or_else(|| line.trim().to_string());
        let (vendor, recommended) = if lower.contains("[10de:") {
            let legacy_nvidia = lower.contains("gtx 9")
                || lower.contains("gtx 10")
                || lower.contains("gt 7")
                || lower.contains("gt 10")
                || lower.contains("gm10")
                || lower.contains("gm20")
                || lower.contains("gp10")
                || lower.contains("gk10")
                || lower.contains("gk20");
            if legacy_nvidia {
                ("NVIDIA".to_string(), GpuChoice::NvidiaNouveau)
            } else {
                ("NVIDIA".to_string(), GpuChoice::NvidiaOpen)
            }
        } else if lower.contains("[1002:") {
            ("AMD".to_string(), GpuChoice::Amd)
        } else if lower.contains("[1af4:") {
            ("VirtIO".to_string(), GpuChoice::QemuVirtio)
        } else if lower.contains("[15ad:") {
            ("VMware".to_string(), GpuChoice::VmwareSvga)
        } else if lower.contains("[80ee:") {
            ("VirtualBox".to_string(), GpuChoice::VirtualBox)
        } else if lower.contains("[8086:") {
            let legacy_intel = lower.contains("hd graphics 2")
                || lower.contains("hd graphics 3")
                || lower.contains("hd graphics 4")
                || lower.contains("gma ")
                || lower.contains("haswell")
                || lower.contains("ivy bridge")
                || lower.contains("sandy bridge");
            if legacy_intel {
                ("Intel".to_string(), GpuChoice::IntelLegacy)
            } else {
                ("Intel".to_string(), GpuChoice::IntelModern)
            }
        } else if lower.contains("nvidia") || lower.contains("geforce") {
            ("NVIDIA".to_string(), GpuChoice::NvidiaOpen)
        } else if lower.contains("amd") || lower.contains("radeon") || lower.contains("advanced micro devices") {
            ("AMD".to_string(), GpuChoice::Amd)
        } else if lower.contains("virtio") || lower.contains("qxl") {
            ("VirtIO".to_string(), GpuChoice::QemuVirtio)
        } else if lower.contains("vmware") {
            ("VMware".to_string(), GpuChoice::VmwareSvga)
        } else if lower.contains("virtualbox") {
            ("VirtualBox".to_string(), GpuChoice::VirtualBox)
        } else if lower.contains("intel") {
            ("Intel".to_string(), GpuChoice::IntelModern)
        } else {
            ("Generic".to_string(), GpuChoice::Basic)
        };
        gpus.push(GpuInfo {
            vendor,
            name,
            slot,
            recommended,
        });
    }
    gpus
}

pub fn suggest_gpu_choice(gpus: &[GpuInfo]) -> GpuChoice {
    let has_nvidia = gpus.iter().any(|g| g.vendor == "NVIDIA");
    let has_intel = gpus.iter().any(|g| g.vendor == "Intel");
    let has_amd = gpus.iter().any(|g| g.vendor == "AMD");
    if has_intel && has_nvidia {
        GpuChoice::HybridIntelNvidia
    } else if has_amd && has_nvidia {
        GpuChoice::HybridAmdNvidia
    } else if let Some(first) = gpus.first() {
        first.recommended
    } else {
        GpuChoice::Basic
    }
}

pub fn list_timezones() -> Vec<String> {
    let mut zones = vec!["UTC".to_string()];
    let root = Path::new("/usr/share/zoneinfo");
    if let Ok(entries) = fs::read_dir(root) {
        let mut collected = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !matches!(
                name.as_str(),
                "Africa"
                    | "America"
                    | "Antarctica"
                    | "Asia"
                    | "Atlantic"
                    | "Australia"
                    | "Europe"
                    | "Indian"
                    | "Pacific"
            ) {
                continue;
            }
            let path = entry.path();
            if path.is_dir()
                && let Ok(sub) = fs::read_dir(&path)
            {
                for s in sub.flatten() {
                    let spath = s.path();
                    let sname = s.file_name().to_string_lossy().to_string();
                    if spath.is_file() {
                        collected.push(format!("{}/{}", name, sname));
                    } else if spath.is_dir()
                        && let Ok(sub2) = fs::read_dir(&spath)
                    {
                        for s2 in sub2.flatten() {
                            if s2.path().is_file() {
                                collected.push(format!(
                                    "{}/{}/{}",
                                    name,
                                    sname,
                                    s2.file_name().to_string_lossy()
                                ));
                            }
                        }
                    }
                }
            }
        }
        collected.sort();
        collected.dedup();
        zones.extend(collected);
    }
    zones
}

pub fn compute_free_regions(
    disk_path: &str,
    disk_size: u64,
    pt_type: &str,
    sector_size: u64,
    spans: &[(u64, u64)],
    first_usable_byte: u64,
    last_usable_byte: u64,
) -> Vec<FreeSpaceRegion> {
    let sec = sector_size.max(512);
    let start_bound = first_usable_byte.max(ALIGN_BYTES);
    let mut end_bound = if last_usable_byte > 0 {
        last_usable_byte.min(disk_size)
    } else {
        disk_size
    };
    if (pt_type == "gpt" || pt_type == "none") && end_bound == disk_size && disk_size > 2 * ALIGN_BYTES {
        end_bound = disk_size.saturating_sub(ALIGN_BYTES);
    }
    if pt_type == "none" || spans.is_empty() {
        let aligned_start = align_up(start_bound, ALIGN_BYTES.max(sec));
        let aligned_end = align_down(end_bound, ALIGN_BYTES.max(sec));
        if aligned_end.saturating_sub(aligned_start) >= MIN_FREE_GAP_BYTES {
            return vec![FreeSpaceRegion {
                disk_path: disk_path.to_string(),
                start_bytes: aligned_start,
                end_bytes: aligned_end,
                size_bytes: aligned_end - aligned_start,
            }];
        }
        return Vec::new();
    }
    let mut sorted = spans.to_vec();
    sorted.sort_by_key(|(s, e)| (*s, *e));
    let mut regions = Vec::new();
    let mut cursor = start_bound;
    for (s, e) in sorted {
        let seg_start = s.max(start_bound);
        let seg_end = e.min(end_bound);
        if seg_start > cursor {
            let a_start = align_up(cursor, ALIGN_BYTES.max(sec));
            let a_end = align_down(seg_start, ALIGN_BYTES.max(sec));
            if a_end > a_start && a_end - a_start >= MIN_FREE_GAP_BYTES {
                regions.push(FreeSpaceRegion {
                    disk_path: disk_path.to_string(),
                    start_bytes: a_start,
                    end_bytes: a_end,
                    size_bytes: a_end - a_start,
                });
            }
        }
        if seg_end > cursor {
            cursor = seg_end;
        }
    }
    if end_bound > cursor {
        let a_start = align_up(cursor, ALIGN_BYTES.max(sec));
        let a_end = align_down(end_bound, ALIGN_BYTES.max(sec));
        if a_end > a_start && a_end - a_start >= MIN_FREE_GAP_BYTES {
            regions.push(FreeSpaceRegion {
                disk_path: disk_path.to_string(),
                start_bytes: a_start,
                end_bytes: a_end,
                size_bytes: a_end - a_start,
            });
        }
    }
    regions
}

fn align_up(val: u64, align: u64) -> u64 {
    if align == 0 {
        return val;
    }
    val.div_ceil(align) * align
}

fn align_down(val: u64, align: u64) -> u64 {
    if align == 0 {
        return val;
    }
    (val / align) * align
}

pub fn parse_partition_number(path: &str) -> Option<u32> {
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

pub fn detect_windows_on_disk(
    disk_path: &str,
    pt_type: &str,
    partitions: &[PartitionInfo],
    firmware: FirmwareMode,
    check_efi_files: bool,
) -> Option<WindowsInfo> {
    let esp_part = partitions.iter().find(|p| p.is_esp);
    let mut has_efi_bootmgr = false;
    if let Some(esp) = esp_part {
        if check_efi_files {
            has_efi_bootmgr = check_esp_for_windows_efi(esp);
        } else if pt_type == "gpt" {
            has_efi_bootmgr = true;
        }
    }
    let ntfs_part = partitions.iter().find(|p| {
        p.is_windows
            && !p.is_windows_recovery
            && (has_efi_bootmgr
                || p.label.to_lowercase().contains("windows")
                || p.label.to_lowercase().contains("system")
                || p.label.to_lowercase() == "os")
    })?;
    if pt_type == "gpt" && check_efi_files && esp_part.is_some() && !has_efi_bootmgr {
        let lbl = ntfs_part.label.to_lowercase();
        if !lbl.contains("windows") && lbl != "os" {
            return None;
        }
    }
    let boot_mode = if pt_type == "gpt" && esp_part.is_some() {
        FirmwareMode::Uefi
    } else if pt_type == "dos" {
        FirmwareMode::Bios
    } else {
        firmware
    };
    Some(WindowsInfo {
        disk_path: disk_path.to_string(),
        ntfs_partition: ntfs_part.path.clone(),
        esp_partition: esp_part.map(|e| e.path.clone()),
        boot_mode,
        has_efi_bootmgr,
    })
}

fn check_esp_for_windows_efi(esp: &PartitionInfo) -> bool {
    if !esp.mountpoint.is_empty() {
        let candidate_upper = Path::new(&esp.mountpoint).join("EFI/Microsoft/Boot/bootmgfw.efi");
        let candidate_lower = Path::new(&esp.mountpoint).join("efi/microsoft/boot/bootmgfw.efi");
        return candidate_upper.exists() || candidate_lower.exists();
    }
    if !is_root() {
        return false;
    }
    let tmp = Path::new("/tmp/kyokai-probe-esp");
    if fs::create_dir_all(tmp).is_err() {
        return false;
    }
    let mounted = Command::new("mount")
        .args(["-o", "ro,nosuid,nodev,noexec", &esp.path])
        .arg(tmp)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let mut found = false;
    if mounted {
        found = tmp.join("EFI/Microsoft/Boot/bootmgfw.efi").exists()
            || tmp.join("efi/microsoft/boot/bootmgfw.efi").exists();
        let _ = Command::new("umount").arg(tmp).output();
    }
    let _ = fs::remove_dir(tmp);
    found
}

fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
        .unwrap_or(false)
}

type SfdiskPartitionRow = (String, u64, u64, String);
type SfdiskLayout = (String, u64, u64, u64, Vec<SfdiskPartitionRow>);

fn read_sfdisk_layout(disk_path: &str) -> Option<SfdiskLayout> {
    let output = Command::new("sfdisk")
        .args(["-J", disk_path])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let parsed: SfdiskOutput = serde_json::from_slice(&output.stdout).ok()?;
    let pt = parsed.partitiontable;
    let sec = pt.sectorsize.max(512);
    let label = pt.label.unwrap_or_else(|| "none".to_string()).to_lowercase();
    let first = pt.firstlba.saturating_mul(sec);
    let last = pt.lastlba.saturating_add(1).saturating_mul(sec);
    let parts = pt
        .partitions
        .into_iter()
        .filter_map(|p| {
            let node = p.node?;
            let start_b = p.start.saturating_mul(sec);
            let end_b = p.start.saturating_add(p.size).saturating_mul(sec);
            Some((node, start_b, end_b, p.part_type.unwrap_or_default().to_lowercase()))
        })
        .collect();
    Some((label, sec, first, last, parts))
}

fn detect_live_boot_disk() -> Option<String> {
    for target in ["/run/archiso/bootmnt", "/run/archiso/loop_mnt", "/run/kyokai/bootmnt"] {
        if let Ok(out) = Command::new("findmnt")
            .args(["-n", "-o", "SOURCE", target])
            .output()
            && out.status.success()
        {
            let mut src = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if src.starts_with("/dev/loop")
                && let Ok(lo) = Command::new("losetup")
                    .args(["-n", "-O", "BACK-FILE", &src])
                    .output()
            {
                let back = String::from_utf8_lossy(&lo.stdout).trim().to_string();
                if !back.is_empty()
                    && let Ok(df) = Command::new("df")
                        .args(["--output=source", &back])
                        .output()
                    && let Some(dev_line) = String::from_utf8_lossy(&df.stdout).lines().nth(1)
                {
                    let dev = dev_line.trim();
                    if dev.starts_with("/dev/") {
                        src = dev.to_string();
                    }
                }
            }
            if src.starts_with("/dev/") {
                if let Ok(pk) = Command::new("lsblk")
                    .args(["-n", "-o", "PKNAME", &src])
                    .output()
                {
                    let parent = String::from_utf8_lossy(&pk.stdout).trim().to_string();
                    if !parent.is_empty() {
                        return Some(format!("/dev/{}", parent));
                    }
                }
                return Some(src);
            }
        }
    }
    None
}

pub fn probe_disks(firmware: FirmwareMode) -> Vec<DiskInfo> {
    let output = Command::new("lsblk")
        .args([
            "-J",
            "-b",
            "-o",
            "PATH,NAME,SIZE,TYPE,MODEL,TRAN,PTTYPE,FSTYPE,LABEL,PARTTYPE,MOUNTPOINT,RO,LOG-SEC",
        ])
        .output();
    let Ok(out) = output else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let Ok(parsed) = serde_json::from_slice::<LsblkOutput>(&out.stdout) else {
        return Vec::new();
    };
    let live_disk = detect_live_boot_disk();
    let mut disks = Vec::new();
    for dev in parsed.blockdevices {
        if dev.dev_type != "disk" || dev.ro || dev.size < MIN_FREE_GAP_BYTES {
            continue;
        }
        let path = dev.path.unwrap_or_else(|| format!("/dev/{}", dev.name));
        if path.starts_with("/dev/loop")
            || path.starts_with("/dev/zram")
            || path.starts_with("/dev/ram")
            || path.starts_with("/dev/sr")
        {
            continue;
        }
        if live_disk.as_deref() == Some(path.as_str()) {
            continue;
        }
        let mut pt_type = dev
            .pttype
            .unwrap_or_else(|| "none".to_string())
            .to_lowercase();
        let mut sec_size = dev.log_sec.max(512);
        let mut first_byte = ALIGN_BYTES;
        let mut last_byte = dev.size;
        let sfdisk_data = read_sfdisk_layout(&path);
        let mut sf_map = Vec::new();
        if let Some((sf_label, sf_sec, sf_first, sf_last, sf_parts)) = sfdisk_data {
            if !sf_label.is_empty() {
                pt_type = sf_label;
            }
            sec_size = sf_sec;
            if sf_first > 0 {
                first_byte = sf_first;
            }
            if sf_last > 0 {
                last_byte = sf_last;
            }
            sf_map = sf_parts;
        }
        let mut partitions = Vec::new();
        let mut spans = Vec::new();
        for child in dev.children {
            if child.dev_type != "part" {
                continue;
            }
            let cpath = child.path.unwrap_or_else(|| format!("/dev/{}", child.name));
            let mut fstype = child.fstype.unwrap_or_default().to_lowercase();
            if fstype.is_empty()
                && let Some(t) = get_blkid_tag(&cpath, "TYPE")
            {
                fstype = t.to_lowercase();
            }
            let mut part_label = child.label.unwrap_or_default();
            if part_label.is_empty()
                && let Some(l) = get_blkid_tag(&cpath, "LABEL")
            {
                part_label = l;
            }
            let part_type_raw = child.parttype.unwrap_or_default().to_lowercase();
            let sf_match = sf_map.iter().find(|(n, _, _, _)| n == &cpath);
            let (start_bytes, end_bytes, sf_type) = match sf_match {
                Some((_, s, e, t)) => (*s, *e, t.clone()),
                None => (0, 0, String::new()),
            };
            if end_bytes > start_bytes {
                spans.push((start_bytes, end_bytes));
            }
            let ptype = if !part_type_raw.is_empty() {
                part_type_raw
            } else {
                sf_type
            };
            let is_esp = ptype == GPT_ESP_GUID
                || ptype == "0xef"
                || ptype == "ef"
                || (fstype == "vfat" && child.mountpoint == Some("/boot/efi".to_string()));
            let is_windows_recovery = ptype == GPT_WIN_RECOVERY_GUID
                || part_label.to_lowercase().contains("recovery");
            let label_lower = part_label.to_lowercase();
            let is_windows = (fstype == "ntfs"
                && (ptype == GPT_WIN_BASIC_GUID
                    || ptype == "0x7"
                    || ptype == "0x07"
                    || ptype == "7"
                    || ptype.is_empty()))
                && !is_windows_recovery
                && (label_lower.contains("windows")
                    || label_lower.contains("system")
                    || label_lower == "os"
                    || ptype == GPT_WIN_BASIC_GUID);
            partitions.push(PartitionInfo {
                number: parse_partition_number(&cpath),
                path: cpath,
                start_bytes,
                end_bytes,
                size_bytes: child.size,
                fstype,
                label: part_label,
                part_type: ptype,
                mountpoint: child.mountpoint.unwrap_or_default(),
                is_esp,
                is_windows,
                is_windows_recovery,
            });
        }
        let free_regions = compute_free_regions(
            &path,
            dev.size,
            &pt_type,
            sec_size,
            &spans,
            first_byte,
            last_byte,
        );
        let windows = detect_windows_on_disk(&path, &pt_type, &partitions, firmware, true);
        disks.push(DiskInfo {
            path,
            size_bytes: dev.size,
            model: dev.model.unwrap_or_else(|| "Unknown Drive".to_string()).trim().to_string(),
            transport: dev.tran.unwrap_or_else(|| "block".to_string()),
            pt_type,
            sector_size: sec_size,
            partitions,
            free_regions,
            windows,
        });
    }
    disks
}

pub fn probe_system() -> SystemProbe {
    let firmware = detect_firmware();
    let disks = probe_disks(firmware);
    let gpus = detect_gpus();
    let cpu_vendor = detect_cpu_vendor();
    let total_ram_mib = detect_total_ram_mib();
    let network_online = detect_network_online();
    let windows_hosts = disks.iter().filter_map(|d| d.windows.clone()).collect();
    let timezones = list_timezones();
    SystemProbe {
        firmware,
        disks,
        gpus,
        cpu_vendor,
        total_ram_mib,
        network_online,
        windows_hosts,
        timezones,
    }
}

pub fn get_blkid_tag(partition: &str, tag: &str) -> Option<String> {
    if let Ok(out) = Command::new("blkid")
        .args(["-s", tag, "-o", "value", partition])
        .output()
        && out.status.success()
    {
        let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !val.is_empty() {
            return Some(val);
        }
    }
    let lsblk_col = match tag {
        "TYPE" => Some("FSTYPE"),
        "LABEL" => Some("LABEL"),
        "UUID" => Some("UUID"),
        "PARTUUID" => Some("PARTUUID"),
        _ => None,
    };
    if let Some(col) = lsblk_col
        && let Ok(out) = Command::new("lsblk")
            .args(["-n", "-o", col, partition])
            .output()
        && out.status.success()
    {
        let val = String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if !val.is_empty() {
            return Some(val);
        }
    }
    let out = Command::new("blkid")
        .args(["-p", "-s", tag, "-o", "value", partition])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if val.is_empty() { None } else { Some(val) }
}

pub fn get_partuuid(partition: &str) -> Option<String> {
    get_blkid_tag(partition, "PARTUUID")
}

pub fn get_fs_uuid(partition: &str) -> Option<String> {
    get_blkid_tag(partition, "UUID")
}
