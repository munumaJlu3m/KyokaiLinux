use crate::catalog::DESKTOPS;
use crate::disk::{RollbackStack, validate_target};
use crate::i18n::{UiLang, strings};
use crate::mirror::RankedMirror;
use crate::model::{
    DiskInfo, ESP_SIZE_MIB, GpuVendor, InstallConfig, InstallTargetMode, KernelChoice,
    MIN_ROOT_BYTES, NetworkStack, SystemProbe,
};
use crate::probe::suggest_gpu_choice;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Language,
    Disk,
    Kernel,
    LtsBackup,
    GpuVendor,
    Gpu,
    Environment,
    Hostname,
    Username,
    Password,
    TimezoneRegion,
    TimezoneCity,
    Snapshots,
    Network,
    Gaming,
    Storage,
    Mirror,
    Summary,
    Installing,
    Done,
}

impl Screen {
    pub fn title(self, lang: UiLang) -> &'static str {
        let s = strings(lang);
        match self {
            Self::Language => s.step_language,
            Self::Disk => s.step_disk,
            Self::Kernel => s.step_kernel,
            Self::LtsBackup => s.step_lts_backup,
            Self::GpuVendor => s.step_gpu_vendor,
            Self::Gpu => s.step_gpu,
            Self::Environment => s.step_env,
            Self::Hostname => s.step_hostname,
            Self::Username => s.step_username,
            Self::Password => s.step_password,
            Self::TimezoneRegion => s.step_tz_region,
            Self::TimezoneCity => s.step_tz_city,
            Self::Snapshots => s.step_snapshots,
            Self::Network => s.step_network,
            Self::Gaming => s.step_gaming,
            Self::Storage => s.step_storage,
            Self::Mirror => s.step_mirror,
            Self::Summary => s.step_summary,
            Self::Installing => s.step_installing,
            Self::Done => s.step_done,
        }
    }
}

#[derive(Debug, Clone)]
pub enum TargetOption {
    UseFreeSpace {
        disk: DiskInfo,
        start_bytes: u64,
        end_bytes: u64,
        size_bytes: u64,
        existing_esp: Option<String>,
        windows_esp: Option<String>,
        windows_disk: Option<String>,
    },
    UseCustomPartition {
        disk: DiskInfo,
        root_partition: String,
        part_size_bytes: u64,
        part_fstype: String,
        part_label: String,
        efi_partition: Option<String>,
        format_efi: bool,
    },
    LaunchCfdisk {
        disk: DiskInfo,
    },
    WipeEntireDisk {
        disk: DiskInfo,
    },
}

#[derive(Debug, Clone)]
pub enum Modal {
    ConfirmCancelInstall,
    ConfirmQuitRollback,
    ConfirmWipe { disk_path: String, size_bytes: u64 },
    ConfirmFormatPartition {
        root_partition: String,
        size_bytes: u64,
        fstype: String,
        label: String,
        efi_to_format: Option<String>,
    },
    ErrorBanner(String),
    Notice(String),
}

#[derive(Debug, Clone, Default)]
pub struct InstallStats {
    pub phase: String,
    pub current_item: String,
    pub downloaded_pkgs: usize,
    pub installed_pkgs: usize,
    pub total_pkgs: usize,
    pub downloaded_bytes: u64,
    pub speed_bps: u64,
}

pub enum InstallMessage {
    Progress(f64, String),
    Step(String),
    Stats(InstallStats),
    Finished(Result<(), String>, RollbackStack),
}

pub struct App {
    pub screen: Screen,
    pub lang: UiLang,
    pub lang_cursor: usize,
    pub dry_run: bool,
    pub probe: SystemProbe,
    pub config: InstallConfig,
    pub target_options: Vec<TargetOption>,
    pub target_cursor: usize,
    pub kernel_cursor: usize,
    pub lts_backup_cursor: usize,
    pub gpu_vendor_cursor: usize,
    pub selected_gpu_vendor: GpuVendor,
    pub gpu_cursor: usize,
    pub env_cursor: usize,
    pub selected_envs: Vec<String>,
    pub tz_region_cursor: usize,
    pub tz_city_cursor: usize,
    pub selected_tz_region: String,
    pub snap_cursor: usize,
    pub net_cursor: usize,
    pub gaming_cursor: usize,
    pub storage_cursor: usize,
    pub mirror_options: Vec<RankedMirror>,
    pub mirror_cursor: usize,
    pub mirrors_probed: bool,
    pub mirror_probing: bool,
    pub start_mirror_probe_requested: bool,
    pub summary_cursor: usize,
    pub done_cursor: usize,
    pub reboot_requested: bool,
    pub modal: Option<Modal>,
    pub install_progress: f64,
    pub install_stage: String,
    pub install_stats: InstallStats,
    pub install_steps: Vec<String>,
    pub install_error: Option<String>,
    pub install_cancelled: bool,
    pub install_done_ok: bool,
    pub cancel_flag: Arc<AtomicBool>,
    pub rollback: RollbackStack,
    pub should_quit: bool,
    pub launch_cfdisk_disk: Option<String>,
    pub start_install_requested: bool,
}

impl App {
    pub fn new(probe: SystemProbe, dry_run: bool) -> Self {
        let suggested_gpu = suggest_gpu_choice(&probe.gpus);
        let selected_gpu_vendor = suggested_gpu.vendor();
        let gpu_vendor_cursor = GpuVendor::ALL
            .iter()
            .position(|v| *v == selected_gpu_vendor)
            .unwrap_or(0);
        let gpu_cursor = selected_gpu_vendor
            .choices()
            .iter()
            .position(|g| *g == suggested_gpu)
            .unwrap_or(0);
        let mut config = InstallConfig {
            firmware: probe.firmware,
            gpu: suggested_gpu,
            ..InstallConfig::default()
        };
        let target_options = build_target_options(&probe);
        if let Some(first_safe) = target_options
            .iter()
            .position(|o| matches!(o, TargetOption::UseFreeSpace { .. }))
            && let Some(t) = option_to_target(&target_options[first_safe])
        {
            config.target = Some(t);
        }
        let target_cursor = target_options
            .iter()
            .position(|o| matches!(o, TargetOption::UseFreeSpace { .. }))
            .unwrap_or(0);
        Self {
            screen: Screen::Language,
            lang: UiLang::En,
            lang_cursor: 0,
            dry_run,
            probe,
            config,
            target_options,
            target_cursor,
            kernel_cursor: 0,
            lts_backup_cursor: 0,
            gpu_vendor_cursor,
            selected_gpu_vendor,
            gpu_cursor,
            env_cursor: 0,
            selected_envs: Vec::new(),
            tz_region_cursor: 0,
            tz_city_cursor: 0,
            selected_tz_region: String::new(),
            snap_cursor: 0,
            net_cursor: 0,
            gaming_cursor: 0,
            storage_cursor: 0,
            mirror_options: Vec::new(),
            mirror_cursor: 0,
            mirrors_probed: false,
            mirror_probing: false,
            start_mirror_probe_requested: false,
            summary_cursor: 0,
            done_cursor: 0,
            reboot_requested: false,
            modal: None,
            install_progress: 0.0,
            install_stage: String::new(),
            install_stats: InstallStats::default(),
            install_steps: Vec::new(),
            install_error: None,
            install_cancelled: false,
            install_done_ok: false,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            rollback: RollbackStack::new(),
            should_quit: false,
            launch_cfdisk_disk: None,
            start_install_requested: false,
        }
    }

    pub fn refresh_probe(&mut self, probe: SystemProbe) {
        self.probe = probe;
        self.target_options = build_target_options(&self.probe);
        if self.target_cursor >= self.target_options.len() {
            self.target_cursor = 0;
        }
    }

    pub fn ensure_mirrors_probed(&mut self) {
        if self.mirrors_probed || self.mirror_probing {
            return;
        }
        if self.dry_run {
            self.mirrors_probed = true;
            self.mirror_options = vec![
                RankedMirror {
                    url: "https://mirror.yandex.ru/archlinux/$repo/os/$arch".to_string(),
                    speed_bps: 0,
                    latency_ms: 24,
                },
                RankedMirror {
                    url: "https://mirror.nl.leaseweb.net/archlinux/$repo/os/$arch".to_string(),
                    speed_bps: 0,
                    latency_ms: 58,
                },
                RankedMirror {
                    url: "https://geo.mirror.pkgbuild.com/$repo/os/$arch".to_string(),
                    speed_bps: 0,
                    latency_ms: 112,
                },
            ];
            return;
        }
        self.mirror_probing = true;
        self.start_mirror_probe_requested = true;
    }

    pub fn timezone_regions(&self) -> Vec<String> {
        let mut regions = Vec::new();
        let mut has_utc = false;
        for z in &self.probe.timezones {
            if z == "UTC" {
                has_utc = true;
            } else if let Some((r, _)) = z.split_once('/')
                && !regions.iter().any(|x| x == r)
            {
                regions.push(r.to_string());
            }
        }
        regions.sort();
        if has_utc || regions.is_empty() {
            regions.push("UTC".to_string());
        }
        regions
    }

    pub fn timezone_cities(&self, region: &str) -> Vec<String> {
        let prefix = format!("{}/", region);
        let mut cities: Vec<String> = self
            .probe
            .timezones
            .iter()
            .filter_map(|z| z.strip_prefix(&prefix).map(|c| c.to_string()))
            .collect();
        cities.sort();
        cities
    }

    pub fn toggle_current_env(&mut self) {
        let Some(entry) = DESKTOPS.get(self.env_cursor) else {
            return;
        };
        let id = entry.id.to_string();
        if id == "minimal-tty" {
            self.selected_envs.clear();
            self.selected_envs.push(id);
            return;
        }
        self.selected_envs.retain(|x| x != "minimal-tty");
        if let Some(pos) = self.selected_envs.iter().position(|x| x == &id) {
            self.selected_envs.remove(pos);
        } else {
            self.selected_envs.push(id);
        }
    }

    pub fn apply_current_target(&mut self) -> Result<(), String> {
        let s = strings(self.lang);
        let Some(opt) = self.target_options.get(self.target_cursor).cloned() else {
            return Err(s.err_no_disk.to_string());
        };
        match opt {
            TargetOption::LaunchCfdisk { disk } => {
                self.launch_cfdisk_disk = Some(disk.path);
                Ok(())
            }
            TargetOption::WipeEntireDisk { disk } => {
                let target = InstallTargetMode::WipeEntireDisk {
                    disk_path: disk.path.clone(),
                    size_bytes: disk.size_bytes,
                };
                validate_target(&target)?;
                self.config.target = Some(target);
                self.modal = Some(Modal::ConfirmWipe {
                    disk_path: disk.path,
                    size_bytes: disk.size_bytes,
                });
                Ok(())
            }
            TargetOption::UseCustomPartition {
                disk,
                root_partition,
                part_size_bytes,
                part_fstype,
                part_label,
                efi_partition,
                format_efi,
            } => {
                let target = InstallTargetMode::CustomPartitioned {
                    disk_path: disk.path.clone(),
                    root_partition: root_partition.clone(),
                    efi_partition: efi_partition.clone(),
                    format_efi,
                    windows_esp: disk.windows.as_ref().and_then(|w| w.esp_partition.clone()),
                    windows_disk: disk.windows.as_ref().map(|w| w.disk_path.clone()),
                };
                if efi_partition.is_none() {
                    return Err(s.err_no_esp.to_string());
                }
                validate_target(&target)?;
                self.config.target = Some(target);
                self.modal = Some(Modal::ConfirmFormatPartition {
                    root_partition,
                    size_bytes: part_size_bytes,
                    fstype: part_fstype,
                    label: part_label,
                    efi_to_format: if format_efi { efi_partition } else { None },
                });
                Ok(())
            }
            other => {
                let target = option_to_target(&other)
                    .ok_or_else(|| s.err_target_invalid.to_string())?;
                validate_target(&target)?;
                self.config.target = Some(target);
                self.screen = Screen::Kernel;
                Ok(())
            }
        }
    }

    pub fn request_cancel_install(&mut self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.install_cancelled = true;
    }

    pub fn move_up(&mut self) {
        match self.screen {
            Screen::Language => self.lang_cursor = self.lang_cursor.saturating_sub(1),
            Screen::Disk => self.target_cursor = self.target_cursor.saturating_sub(1),
            Screen::Kernel => self.kernel_cursor = self.kernel_cursor.saturating_sub(1),
            Screen::LtsBackup => self.lts_backup_cursor = self.lts_backup_cursor.saturating_sub(1),
            Screen::GpuVendor => self.gpu_vendor_cursor = self.gpu_vendor_cursor.saturating_sub(1),
            Screen::Gpu => self.gpu_cursor = self.gpu_cursor.saturating_sub(1),
            Screen::Environment => self.env_cursor = self.env_cursor.saturating_sub(1),
            Screen::TimezoneRegion => {
                self.tz_region_cursor = self.tz_region_cursor.saturating_sub(1)
            }
            Screen::TimezoneCity => self.tz_city_cursor = self.tz_city_cursor.saturating_sub(1),
            Screen::Snapshots => self.snap_cursor = self.snap_cursor.saturating_sub(1),
            Screen::Network => self.net_cursor = self.net_cursor.saturating_sub(1),
            Screen::Gaming => self.gaming_cursor = self.gaming_cursor.saturating_sub(1),
            Screen::Storage => self.storage_cursor = self.storage_cursor.saturating_sub(1),
            Screen::Mirror => self.mirror_cursor = self.mirror_cursor.saturating_sub(1),
            Screen::Summary => self.summary_cursor = self.summary_cursor.saturating_sub(1),
            Screen::Done => self.done_cursor = self.done_cursor.saturating_sub(1),
            _ => {}
        }
    }

    pub fn move_down(&mut self) {
        match self.screen {
            Screen::Language => {
                if self.lang_cursor + 1 < UiLang::ALL.len() {
                    self.lang_cursor += 1;
                }
            }
            Screen::Disk => {
                if self.target_cursor + 1 < self.target_options.len() {
                    self.target_cursor += 1;
                }
            }
            Screen::Kernel => {
                if self.kernel_cursor + 1 < KernelChoice::ALL.len() {
                    self.kernel_cursor += 1;
                }
            }
            Screen::LtsBackup => {
                if self.lts_backup_cursor < 1 {
                    self.lts_backup_cursor += 1;
                }
            }
            Screen::GpuVendor => {
                if self.gpu_vendor_cursor + 1 < GpuVendor::ALL.len() {
                    self.gpu_vendor_cursor += 1;
                }
            }
            Screen::Gpu => {
                let len = self.selected_gpu_vendor.choices().len();
                if self.gpu_cursor + 1 < len {
                    self.gpu_cursor += 1;
                }
            }
            Screen::Environment => {
                if self.env_cursor + 1 < DESKTOPS.len() {
                    self.env_cursor += 1;
                }
            }
            Screen::TimezoneRegion => {
                let len = self.timezone_regions().len();
                if len > 0 && self.tz_region_cursor + 1 < len {
                    self.tz_region_cursor += 1;
                }
            }
            Screen::TimezoneCity => {
                let len = self.timezone_cities(&self.selected_tz_region).len();
                if len > 0 && self.tz_city_cursor + 1 < len {
                    self.tz_city_cursor += 1;
                }
            }
            Screen::Snapshots => {
                if self.snap_cursor < 1 {
                    self.snap_cursor += 1;
                }
            }
            Screen::Network => {
                if self.net_cursor < 1 {
                    self.net_cursor += 1;
                }
            }
            Screen::Gaming => {
                if self.gaming_cursor < 1 {
                    self.gaming_cursor += 1;
                }
            }
            Screen::Storage => {
                if self.storage_cursor < 1 {
                    self.storage_cursor += 1;
                }
            }
            Screen::Mirror => {
                let total = self.mirror_options.len() + 1;
                if self.mirror_cursor + 1 < total {
                    self.mirror_cursor += 1;
                }
            }
            Screen::Summary => {
                if self.summary_cursor < 1 {
                    self.summary_cursor += 1;
                }
            }
            Screen::Done if self.done_cursor < 1 => {
                self.done_cursor += 1;
            }
            _ => {}
        }
    }

    pub fn go_back(&mut self) {
        match self.screen {
            Screen::Language => {
                if !self.rollback.is_empty() {
                    self.modal = Some(Modal::ConfirmQuitRollback);
                } else {
                    self.should_quit = true;
                }
            }
            Screen::Disk => self.screen = Screen::Language,
            Screen::Kernel => self.screen = Screen::Disk,
            Screen::LtsBackup => self.screen = Screen::Kernel,
            Screen::GpuVendor => {
                if self.config.kernel == KernelChoice::LinuxLts {
                    self.screen = Screen::Kernel;
                } else {
                    self.screen = Screen::LtsBackup;
                }
            }
            Screen::Gpu => self.screen = Screen::GpuVendor,
            Screen::Environment => self.screen = Screen::Gpu,
            Screen::Hostname => self.screen = Screen::Environment,
            Screen::Username => self.screen = Screen::Hostname,
            Screen::Password => self.screen = Screen::Username,
            Screen::TimezoneRegion => self.screen = Screen::Password,
            Screen::TimezoneCity => self.screen = Screen::TimezoneRegion,
            Screen::Snapshots => {
                if self.selected_tz_region.is_empty() || self.selected_tz_region == "UTC" {
                    self.screen = Screen::TimezoneRegion;
                } else {
                    self.screen = Screen::TimezoneCity;
                }
            }
            Screen::Network => self.screen = Screen::Snapshots,
            Screen::Gaming => self.screen = Screen::Network,
            Screen::Storage => self.screen = Screen::Gaming,
            Screen::Mirror => self.screen = Screen::Storage,
            Screen::Summary => self.screen = Screen::Mirror,
            Screen::Installing => self.modal = Some(Modal::ConfirmCancelInstall),
            Screen::Done => self.should_quit = true,
        }
    }

    pub fn advance(&mut self) {
        match self.screen {
            Screen::Language => {
                self.lang = UiLang::ALL[self.lang_cursor];
                self.config.lang_code = self.lang.code().to_string();
                self.screen = Screen::Disk;
            }
            Screen::Disk => {
                if let Err(e) = self.apply_current_target() {
                    self.modal = Some(Modal::ErrorBanner(e));
                }
            }
            Screen::Kernel => {
                self.config.kernel = KernelChoice::ALL[self.kernel_cursor];
                if self.config.kernel == KernelChoice::LinuxLts {
                    self.config.install_lts_backup = false;
                    self.screen = Screen::GpuVendor;
                } else {
                    self.lts_backup_cursor = 0;
                    self.screen = Screen::LtsBackup;
                }
            }
            Screen::LtsBackup => {
                self.config.install_lts_backup = self.lts_backup_cursor == 0;
                self.screen = Screen::GpuVendor;
            }
            Screen::GpuVendor => {
                self.selected_gpu_vendor = GpuVendor::ALL[self.gpu_vendor_cursor];
                let suggested = suggest_gpu_choice(&self.probe.gpus);
                self.gpu_cursor = self
                    .selected_gpu_vendor
                    .choices()
                    .iter()
                    .position(|g| *g == suggested)
                    .unwrap_or(0);
                self.screen = Screen::Gpu;
            }
            Screen::Gpu => {
                let choices = self.selected_gpu_vendor.choices();
                self.config.gpu = choices[self.gpu_cursor.min(choices.len() - 1)];
                self.screen = Screen::Environment;
            }
            Screen::Environment => {
                if self.selected_envs.is_empty() {
                    if let Some(d) = DESKTOPS.get(self.env_cursor) {
                        self.config.desktop_ids = vec![d.id.to_string()];
                    } else {
                        self.config.desktop_ids = vec!["minimal-tty".to_string()];
                    }
                } else {
                    self.config.desktop_ids = self.selected_envs.clone();
                }
                self.screen = Screen::Hostname;
            }
            Screen::Hostname => {
                let h = self.config.hostname.trim().to_string();
                if h.is_empty()
                    || h.starts_with('-')
                    || h.ends_with('-')
                    || !h.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                {
                    self.modal = Some(Modal::ErrorBanner(strings(self.lang).err_hostname.to_string()));
                } else {
                    self.config.hostname = h;
                    self.screen = Screen::Username;
                }
            }
            Screen::Username => {
                let u = self.config.username.trim().to_string();
                let reserved = is_reserved_username(&u);
                if u.is_empty()
                    || u.starts_with('-')
                    || reserved
                    || !u
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
                {
                    self.modal = Some(Modal::ErrorBanner(strings(self.lang).err_username.to_string()));
                } else {
                    self.config.username = u;
                    self.screen = Screen::Password;
                }
            }
            Screen::Password => {
                if self.config.password.chars().count() < 4 {
                    self.modal = Some(Modal::ErrorBanner(strings(self.lang).err_password.to_string()));
                } else {
                    self.screen = Screen::TimezoneRegion;
                }
            }
            Screen::TimezoneRegion => {
                let regions = self.timezone_regions();
                if let Some(region) = regions.get(self.tz_region_cursor).cloned() {
                    self.selected_tz_region = region.clone();
                    if region == "UTC" {
                        self.config.timezone = "UTC".to_string();
                        self.screen = Screen::Snapshots;
                    } else {
                        self.tz_city_cursor = 0;
                        self.screen = Screen::TimezoneCity;
                    }
                } else {
                    self.config.timezone = "UTC".to_string();
                    self.screen = Screen::Snapshots;
                }
            }
            Screen::TimezoneCity => {
                let cities = self.timezone_cities(&self.selected_tz_region);
                if let Some(city) = cities.get(self.tz_city_cursor) {
                    self.config.timezone = format!("{}/{}", self.selected_tz_region, city);
                } else {
                    self.config.timezone = "UTC".to_string();
                }
                self.screen = Screen::Snapshots;
            }
            Screen::Snapshots => {
                self.config.enable_snapper = self.snap_cursor == 0;
                self.screen = Screen::Network;
            }
            Screen::Network => {
                self.config.network_stack = NetworkStack::ALL[self.net_cursor];
                self.screen = Screen::Gaming;
            }
            Screen::Gaming => {
                self.config.gaming_preset = self.gaming_cursor == 1;
                self.screen = Screen::Storage;
            }
            Screen::Storage => {
                self.config.enable_storage = self.storage_cursor == 1;
                self.ensure_mirrors_probed();
                self.mirror_cursor = 0;
                self.screen = Screen::Mirror;
            }
            Screen::Mirror => {
                if self.mirror_cursor == 0 {
                    if let Some(first) = self.mirror_options.first() {
                        self.config.selected_mirror_url = Some(first.url.clone());
                        self.config.selected_mirror_latency_ms = Some(first.latency_ms);
                    } else {
                        self.config.selected_mirror_url = None;
                        self.config.selected_mirror_latency_ms = None;
                    }
                } else if let Some(m) = self.mirror_options.get(self.mirror_cursor - 1) {
                    self.config.selected_mirror_url = Some(m.url.clone());
                    self.config.selected_mirror_latency_ms = Some(m.latency_ms);
                }
                self.summary_cursor = 0;
                self.screen = Screen::Summary;
            }
            Screen::Summary => {
                if self.summary_cursor == 1 {
                    self.screen = Screen::Mirror;
                    return;
                }
                self.cancel_flag.store(false, Ordering::SeqCst);
                self.install_steps.clear();
                self.install_stats = InstallStats::default();
                self.install_progress = 0.0;
                self.install_error = None;
                self.install_cancelled = false;
                self.install_done_ok = false;
                self.screen = Screen::Installing;
                self.start_install_requested = true;
            }
            Screen::Installing => {}
            Screen::Done => {
                if self.install_done_ok && !self.dry_run && self.done_cursor == 0 {
                    self.reboot_requested = true;
                }
                self.should_quit = true;
            }
        }
    }
}

pub fn build_target_options(probe: &SystemProbe) -> Vec<TargetOption> {
    let mut opts = Vec::new();
    let min_needed = MIN_ROOT_BYTES + ESP_SIZE_MIB * 1024 * 1024;
    for disk in &probe.disks {
        let win_esp = disk
            .windows
            .as_ref()
            .and_then(|w| w.esp_partition.clone());
        let win_disk = disk.windows.as_ref().map(|w| w.disk_path.clone());
        let existing_esp = disk
            .partitions
            .iter()
            .find(|p| p.is_esp)
            .map(|p| p.path.clone());
        for region in &disk.free_regions {
            if region.size_bytes >= min_needed {
                opts.push(TargetOption::UseFreeSpace {
                    disk: disk.clone(),
                    start_bytes: region.start_bytes,
                    end_bytes: region.end_bytes,
                    size_bytes: region.size_bytes,
                    existing_esp: existing_esp.clone(),
                    windows_esp: win_esp.clone(),
                    windows_disk: win_disk.clone(),
                });
            }
        }
    }
    for disk in &probe.disks {
        let win_esp = disk
            .windows
            .as_ref()
            .and_then(|w| w.esp_partition.clone());
        let formatted_esp = disk
            .partitions
            .iter()
            .find(|p| {
                p.is_esp
                    && win_esp.as_deref() != Some(&p.path)
                    && p.size_bytes >= 256 * 1024 * 1024
                    && p.fstype == "vfat"
            })
            .map(|p| p.path.clone());
        let unformatted_esp = if formatted_esp.is_none() {
            disk.partitions
                .iter()
                .find(|p| {
                    p.is_esp
                        && win_esp.as_deref() != Some(&p.path)
                        && p.size_bytes >= 256 * 1024 * 1024
                        && p.fstype.is_empty()
                })
                .map(|p| p.path.clone())
        } else {
            None
        };
        let (existing_esp, format_efi) = match (formatted_esp, unformatted_esp) {
            (Some(p), _) => (Some(p), false),
            (None, Some(p)) => (Some(p), true),
            (None, None) => (None, false),
        };
        for p in &disk.partitions {
            let safe_linux = !p.is_esp
                && !p.is_windows
                && !p.is_windows_recovery
                && p.mountpoint.trim().is_empty()
                && !matches!(p.fstype.as_str(), "ntfs" | "vfat" | "exfat");
            if safe_linux && p.size_bytes >= MIN_ROOT_BYTES {
                opts.push(TargetOption::UseCustomPartition {
                    disk: disk.clone(),
                    root_partition: p.path.clone(),
                    part_size_bytes: p.size_bytes,
                    part_fstype: p.fstype.clone(),
                    part_label: p.label.clone(),
                    efi_partition: existing_esp.clone(),
                    format_efi,
                });
            }
        }
    }
    for disk in &probe.disks {
        opts.push(TargetOption::LaunchCfdisk { disk: disk.clone() });
    }
    for disk in &probe.disks {
        opts.push(TargetOption::WipeEntireDisk { disk: disk.clone() });
    }
    opts
}

pub fn option_to_target(opt: &TargetOption) -> Option<InstallTargetMode> {
    match opt {
        TargetOption::UseFreeSpace {
            disk,
            start_bytes,
            end_bytes,
            size_bytes,
            existing_esp,
            windows_esp,
            windows_disk,
        } => Some(InstallTargetMode::UseFreeSpace {
            disk_path: disk.path.clone(),
            start_bytes: *start_bytes,
            end_bytes: *end_bytes,
            size_bytes: *size_bytes,
            existing_esp: existing_esp.clone(),
            windows_esp: windows_esp.clone(),
            windows_disk: windows_disk.clone(),
        }),
        TargetOption::WipeEntireDisk { disk } => Some(InstallTargetMode::WipeEntireDisk {
            disk_path: disk.path.clone(),
            size_bytes: disk.size_bytes,
        }),
        TargetOption::UseCustomPartition {
            disk,
            root_partition,
            efi_partition,
            format_efi,
            ..
        } => Some(InstallTargetMode::CustomPartitioned {
            disk_path: disk.path.clone(),
            root_partition: root_partition.clone(),
            efi_partition: efi_partition.clone(),
            format_efi: *format_efi,
            windows_esp: disk.windows.as_ref().and_then(|w| w.esp_partition.clone()),
            windows_disk: disk.windows.as_ref().map(|w| w.disk_path.clone()),
        }),
        TargetOption::LaunchCfdisk { .. } => None,
    }
}

pub fn is_reserved_username(u: &str) -> bool {
    u.starts_with("systemd-")
        || u.starts_with('_')
        || matches!(
            u,
            "root"
                | "bin"
                | "daemon"
                | "mail"
                | "ftp"
                | "http"
                | "nobody"
                | "dbus"
                | "polkitd"
                | "alpm"
                | "greeter"
                | "sddm"
                | "gdm"
                | "lightdm"
                | "ly"
                | "cosmic-greeter"
                | "games"
                | "audio"
                | "video"
                | "input"
                | "storage"
                | "network"
                | "wheel"
                | "users"
                | "lp"
                | "uucp"
                | "adm"
                | "sys"
                | "mem"
                | "kmem"
                | "disk"
                | "tty"
                | "utmp"
                | "kvm"
                | "render"
                | "tss"
                | "uuidd"
                | "git"
                | "avahi"
                | "colord"
                | "geoclue"
                | "rtkit"
                | "pipewire"
                | "dnsmasq"
        )
}
