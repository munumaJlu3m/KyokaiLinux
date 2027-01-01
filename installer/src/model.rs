use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const OS_NAME: &str = "KyokaiLinux";
pub const MIN_ROOT_BYTES: u64 = 16 * 1024 * 1024 * 1024;
pub const ESP_SIZE_MIB: u64 = 1024;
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
    LinuxCachyos,
}

impl KernelChoice {
    pub const ALL: [KernelChoice; 4] = [
        Self::Linux,
        Self::LinuxZen,
        Self::LinuxLts,
        Self::LinuxCachyos,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::LinuxZen => "linux-zen",
            Self::LinuxLts => "linux-lts",
            Self::LinuxCachyos => "linux-cachyos",
        }
    }

    pub fn package(self) -> &'static str {
        self.label()
    }

    pub fn headers_package(self) -> &'static str {
        match self {
            Self::Linux => "linux-headers",
            Self::LinuxZen => "linux-zen-headers",
            Self::LinuxLts => "linux-lts-headers",
            Self::LinuxCachyos => "linux-cachyos-headers",
        }
    }

    pub fn vmlinuz(self) -> &'static str {
        match self {
            Self::Linux => "vmlinuz-linux",
            Self::LinuxZen => "vmlinuz-linux-zen",
            Self::LinuxLts => "vmlinuz-linux-lts",
            Self::LinuxCachyos => "vmlinuz-linux-cachyos",
        }
    }

    pub fn initramfs(self) -> &'static str {
        match self {
            Self::Linux => "initramfs-linux.img",
            Self::LinuxZen => "initramfs-linux-zen.img",
            Self::LinuxLts => "initramfs-linux-lts.img",
            Self::LinuxCachyos => "initramfs-linux-cachyos.img",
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
pub enum NetworkStack {
    NetworkManager,
    SystemdNetworkdIwd,
}

impl NetworkStack {
    pub const ALL: [NetworkStack; 2] = [Self::NetworkManager, Self::SystemdNetworkdIwd];

    pub fn label(self) -> &'static str {
        match self {
            Self::NetworkManager => "NetworkManager",
            Self::SystemdNetworkdIwd => "systemd-networkd + iwd (low RAM)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuVendor {
    Amd,
    Intel,
    Nvidia,
    HybridIntelNvidia,
    HybridAmdNvidia,
    Vm,
    Generic,
}

impl GpuVendor {
    pub const ALL: [GpuVendor; 7] = [
        Self::Amd,
        Self::Intel,
        Self::Nvidia,
        Self::HybridIntelNvidia,
        Self::HybridAmdNvidia,
        Self::Vm,
        Self::Generic,
    ];

    pub fn choices(self) -> &'static [GpuChoice] {
        match self {
            Self::Amd => &[GpuChoice::Amd],
            Self::Intel => &[GpuChoice::IntelModern, GpuChoice::IntelLegacy],
            Self::Nvidia => &[GpuChoice::NvidiaOpen, GpuChoice::NvidiaNouveau],
            Self::HybridIntelNvidia => &[GpuChoice::HybridIntelNvidia],
            Self::HybridAmdNvidia => &[GpuChoice::HybridAmdNvidia],
            Self::Vm => &[
                GpuChoice::QemuVirtio,
                GpuChoice::VmwareSvga,
                GpuChoice::VirtualBox,
            ],
            Self::Generic => &[GpuChoice::Basic],
        }
    }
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
    pub fn vendor(self) -> GpuVendor {
        match self {
            Self::Amd => GpuVendor::Amd,
            Self::IntelModern | Self::IntelLegacy => GpuVendor::Intel,
            Self::NvidiaOpen | Self::NvidiaNouveau => GpuVendor::Nvidia,
            Self::HybridIntelNvidia => GpuVendor::HybridIntelNvidia,
            Self::HybridAmdNvidia => GpuVendor::HybridAmdNvidia,
            Self::QemuVirtio | Self::VmwareSvga | Self::VirtualBox => GpuVendor::Vm,
            Self::Basic => GpuVendor::Generic,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Amd => "AMD Radeon",
            Self::IntelModern => "Intel (Xe / Arc / Gen8+)",
            Self::IntelLegacy => "Intel Legacy (Gen4-Gen7)",
            Self::NvidiaOpen => "NVIDIA Open",
            Self::NvidiaNouveau => "NVIDIA Nouveau",
            Self::HybridIntelNvidia => "Intel + NVIDIA Open",
            Self::HybridAmdNvidia => "AMD + NVIDIA Open",
            Self::QemuVirtio => "VM: QEMU / VirtIO",
            Self::VmwareSvga => "VM: VMware",
            Self::VirtualBox => "VM: VirtualBox",
            Self::Basic => "Basic Mesa",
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
            Self::WaylandCompositor => "Wayland",
            Self::X11WindowManager => "X11",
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallConfig {
    pub firmware: FirmwareMode,
    pub target: Option<InstallTargetMode>,
    pub kernel: KernelChoice,
    pub gpu: GpuChoice,
    pub desktop_ids: Vec<String>,
    pub hostname: String,
    pub username: String,
    pub password: String,
    pub root_same_as_user: bool,
    pub root_password: String,
    pub timezone: String,
    pub enable_snapper: bool,
    pub install_lts_backup: bool,
    pub network_stack: NetworkStack,
    pub gaming_preset: bool,
    #[serde(default)]
    pub enable_storage: bool,
    pub limine_timeout: u32,
    pub selected_mirror_url: Option<String>,
    #[serde(default)]
    pub selected_mirror_latency_ms: Option<u64>,
    #[serde(default)]
    pub lang_code: String,
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            firmware: FirmwareMode::Uefi,
            target: None,
            kernel: KernelChoice::Linux,
            gpu: GpuChoice::Basic,
            desktop_ids: vec!["minimal-tty".to_string()],
            hostname: "kyokai".to_string(),
            username: "lain".to_string(),
            password: String::new(),
            root_same_as_user: true,
            root_password: String::new(),
            timezone: "UTC".to_string(),
            enable_snapper: true,
            install_lts_backup: false,
            network_stack: NetworkStack::NetworkManager,
            gaming_preset: false,
            enable_storage: false,
            limine_timeout: 2,
            selected_mirror_url: None,
            selected_mirror_latency_ms: None,
            lang_code: "en".to_string(),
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
