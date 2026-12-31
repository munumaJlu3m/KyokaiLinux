use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const OS_NAME: &str = "Kyōkai [境界]";
pub const OS_ID: &str = "kyokai";
pub const OS_TAGLINE: &str = "minimalist arch fork // btrfs zstd:3 // limine";
pub const MIN_ROOT_BYTES: u64 = 16 * 1024 * 1024 * 1024;
pub const ESP_SIZE_MIB: u64 = 512;
pub const BIOS_BOOT_MIB: u64 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FirmwareMode {
    Uefi,
    Bios,
}

impl FirmwareMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Uefi => "UEFI",
            Self::Bios => "Legacy BIOS",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KernelChoice {
    Linux,
    LinuxZen,
    LinuxLts,
}

impl KernelChoice {
    pub const ALL: [KernelChoice; 3] = [Self::Linux, Self::LinuxZen, Self::LinuxLts];

    pub fn label(self) -> &'static str {
        match self {
            Self::Linux => "linux (stable rolling)",
            Self::LinuxZen => "linux-zen (desktop tuned)",
            Self::LinuxLts => "linux-lts (long-term stability)",
        }
    }

    pub fn package(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::LinuxZen => "linux-zen",
            Self::LinuxLts => "linux-lts",
        }
    }

    pub fn headers_package(self) -> &'static str {
        match self {
            Self::Linux => "linux-headers",
            Self::LinuxZen => "linux-zen-headers",
            Self::LinuxLts => "linux-lts-headers",
        }
    }

    pub fn vmlinuz(self) -> &'static str {
        match self {
            Self::Linux => "vmlinuz-linux",
            Self::LinuxZen => "vmlinuz-linux-zen",
            Self::LinuxLts => "vmlinuz-linux-lts",
        }
    }

    pub fn initramfs(self) -> &'static str {
        match self {
            Self::Linux => "initramfs-linux.img",
            Self::LinuxZen => "initramfs-linux-zen.img",
            Self::LinuxLts => "initramfs-linux-lts.img",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Linux => "Default Arch kernel with fast updates and broad hardware support.",
            Self::LinuxZen => "Lower latency scheduler tuned for interactive desktop and gaming.",
            Self::LinuxLts => "Conservative kernel line prioritizing years of quiet reliability.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartitionInfo {
    pub path: String,
    pub number: Option<u32>,
    pub start_bytes: u64,
    pub end_bytes: u64,
    pub size_bytes: u64,
    pub fstype: String,
    pub label: String,
    pub part_type: String,
    pub mountpoint: String,
    pub is_esp: bool,
    pub is_windows: bool,
    pub is_windows_recovery: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeSpaceRegion {
    pub disk_path: String,
    pub start_bytes: u64,
    pub end_bytes: u64,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowsInfo {
    pub disk_path: String,
    pub ntfs_partition: String,
    pub esp_partition: Option<String>,
    pub boot_mode: FirmwareMode,
    pub has_efi_bootmgr: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskInfo {
    pub path: String,
    pub size_bytes: u64,
    pub model: String,
    pub transport: String,
    pub pt_type: String,
    pub sector_size: u64,
    pub partitions: Vec<PartitionInfo>,
    pub free_regions: Vec<FreeSpaceRegion>,
    pub windows: Option<WindowsInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpuInfo {
    pub vendor: String,
    pub name: String,
    pub slot: String,
    pub recommended: GpuChoice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuChoice {
    Amd,
    IntelModern,
    IntelLegacy,
    NvidiaOpen,
    NvidiaNouveau,
    HybridIntelNvidia,
    HybridAmdNvidia,
    QemuVirtio,
    VmwareSvga,
    VirtualBox,
    Basic,
}

impl GpuChoice {
    pub const ALL: [GpuChoice; 11] = [
        Self::Amd,
        Self::IntelModern,
        Self::IntelLegacy,
        Self::NvidiaOpen,
        Self::NvidiaNouveau,
        Self::HybridIntelNvidia,
        Self::HybridAmdNvidia,
        Self::QemuVirtio,
        Self::VmwareSvga,
        Self::VirtualBox,
        Self::Basic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Amd => "AMD Radeon (mesa + vulkan-radeon + vaapi)",
            Self::IntelModern => "Intel Modern (Xe / Arc / Gen8+)",
            Self::IntelLegacy => "Intel Legacy (Gen4-Gen7)",
            Self::NvidiaOpen => "NVIDIA Open Kernel (RTX 20+/16xx+)",
            Self::NvidiaNouveau => "NVIDIA Open Source (nouveau + nvk)",
            Self::HybridIntelNvidia => "Hybrid Laptop: Intel + NVIDIA Open",
            Self::HybridAmdNvidia => "Hybrid Laptop: AMD + NVIDIA Open",
            Self::QemuVirtio => "VM: QEMU / KVM / VirtIO",
            Self::VmwareSvga => "VM: VMware SVGA",
            Self::VirtualBox => "VM: VirtualBox",
            Self::Basic => "Minimal Mesa / Software Fallback",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Amd => "Open-source AMDGPU with Vulkan RADV and hardware video decode.",
            Self::IntelModern => "ANV Vulkan, intel-media-driver VAAPI, optimal for modern Intel GPUs.",
            Self::IntelLegacy => "Older libva-intel-driver and Mesa stack for classic Intel iGPUs.",
            Self::NvidiaOpen => "Official nvidia-open kernel module with nvidia-utils and VAAPI bridge.",
            Self::NvidiaNouveau => "Pure open-source driver with NVK Vulkan for older or open-only setups.",
            Self::HybridIntelNvidia => "Intel iGPU driver plus NVIDIA Open discrete driver.",
            Self::HybridAmdNvidia => "AMD iGPU driver plus NVIDIA Open discrete driver.",
            Self::QemuVirtio => "VirtIO GPU Mesa stack with SPICE/QEMU guest agent.",
            Self::VmwareSvga => "Mesa Gallium SVGA3D with open-vm-tools.",
            Self::VirtualBox => "VirtualBox guest utilities with Mesa software/3D support.",
            Self::Basic => "Lightest possible Mesa + llvmpipe fallback.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopCategory {
    Minimal,
    DesktopEnvironment,
    WaylandCompositor,
    X11WindowManager,
}

impl DesktopCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Minimal => "Minimal",
            Self::DesktopEnvironment => "Desktop",
            Self::WaylandCompositor => "Wayland WM",
            Self::X11WindowManager => "X11 WM",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DesktopEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub category: DesktopCategory,
    pub packages: &'static [&'static str],
    pub display_manager: Option<&'static str>,
    pub summary: &'static str,
    pub approx_mb: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstallTargetMode {
    UseFreeSpace {
        disk_path: String,
        start_bytes: u64,
        end_bytes: u64,
        size_bytes: u64,
        existing_esp: Option<String>,
        windows_esp: Option<String>,
        windows_disk: Option<String>,
    },
    WipeEntireDisk {
        disk_path: String,
        size_bytes: u64,
    },
    CustomPartitioned {
        disk_path: String,
        root_partition: String,
        efi_partition: Option<String>,
        format_efi: bool,
        windows_esp: Option<String>,
        windows_disk: Option<String>,
    },
}

impl InstallTargetMode {
    pub fn disk_path(&self) -> &str {
        match self {
            Self::UseFreeSpace { disk_path, .. } => disk_path,
            Self::WipeEntireDisk { disk_path, .. } => disk_path,
            Self::CustomPartitioned { disk_path, .. } => disk_path,
        }
    }

    pub fn summary_line(&self) -> String {
        match self {
            Self::UseFreeSpace {
                disk_path,
                size_bytes,
                existing_esp,
                windows_esp,
                ..
            } => {
                let dual = if windows_esp.is_some() {
                    " [dual-boot safe]"
                } else {
                    ""
                };
                let esp = match (existing_esp, windows_esp) {
                    (_, Some(_)) => "new 512 MiB boot ESP (Windows ESP untouched)".to_string(),
                    (Some(p), None) => format!("new 512 MiB boot ESP (keeping {})", p),
                    (None, None) => "creating new 512 MiB ESP".to_string(),
                };
                format!(
                    "Unallocated space on {} ({}) — {}{}",
                    disk_path,
                    format_bytes(*size_bytes),
                    esp,
                    dual
                )
            }
            Self::WipeEntireDisk {
                disk_path,
                size_bytes,
            } => format!(
                "Erase entire disk {} ({}) and install Kyōkai [境界]",
                disk_path,
                format_bytes(*size_bytes)
            ),
            Self::CustomPartitioned {
                root_partition,
                efi_partition,
                format_efi,
                ..
            } => {
                let esp_txt = match efi_partition {
                    Some(e) if *format_efi => format!("ESP {} (format)", e),
                    Some(e) => format!("ESP {} (keep)", e),
                    None => "BIOS MBR/GPT".to_string(),
                };
                format!("Custom root {} — {}", root_partition, esp_txt)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallConfig {
    pub firmware: FirmwareMode,
    pub target: Option<InstallTargetMode>,
    pub kernel: KernelChoice,
    pub gpu: GpuChoice,
    pub desktop_id: String,
    pub hostname: String,
    pub username: String,
    pub password: String,
    pub root_same_as_user: bool,
    pub root_password: String,
    pub timezone: String,
    pub enable_snapper: bool,
    pub limine_timeout: u32,
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            firmware: FirmwareMode::Uefi,
            target: None,
            kernel: KernelChoice::Linux,
            gpu: GpuChoice::Basic,
            desktop_id: "minimal-tty".to_string(),
            hostname: "kyokai".to_string(),
            username: "lain".to_string(),
            password: String::new(),
            root_same_as_user: true,
            root_password: String::new(),
            timezone: "UTC".to_string(),
            enable_snapper: true,
            limine_timeout: 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemProbe {
    pub firmware: FirmwareMode,
    pub disks: Vec<DiskInfo>,
    pub gpus: Vec<GpuInfo>,
    pub cpu_vendor: String,
    pub total_ram_mib: u64,
    pub network_online: bool,
    pub windows_hosts: Vec<WindowsInfo>,
    pub timezones: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct PlannedAction {
    pub stage: &'static str,
    pub detail: String,
    pub destructive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RollbackAction {
    RestorePartitionTable {
        disk_path: String,
        backup_path: PathBuf,
        pt_type: String,
    },
    Unmount {
        mountpoint: PathBuf,
    },
    RemoveDirIfCreated {
        path: PathBuf,
    },
    RemoveFileIfCreated {
        path: PathBuf,
    },
}

pub fn format_bytes(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const TIB: f64 = GIB * 1024.0;
    let b = bytes as f64;
    if b >= TIB {
        format!("{:.2} TiB", b / TIB)
    } else if b >= GIB {
        format!("{:.1} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.0} MiB", b / MIB)
    } else {
        format!("{} B", bytes)
    }
}
