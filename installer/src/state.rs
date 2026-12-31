use crate::catalog::DESKTOPS;
use crate::disk::{RollbackStack, build_plan, validate_target};
use crate::i18n::{UiLang, strings};
use crate::model::{
    DesktopCategory, DiskInfo, ESP_SIZE_MIB, GpuChoice, InstallConfig, InstallTargetMode,
    KernelChoice, MIN_ROOT_BYTES, PlannedAction, SystemProbe,
};
use crate::probe::suggest_gpu_choice;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Language,
    Disk,
    Kernel,
    Gpu,
    Desktop,
    Account,
    Confirm,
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
            Self::Gpu => s.step_gpu,
            Self::Desktop => s.step_desktop,
            Self::Account => s.step_account,
            Self::Confirm => s.step_confirm,
            Self::Installing => s.step_install,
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
        efi_partition: Option<String>,
    },
    LaunchCfdisk {
        disk: DiskInfo,
    },
    WipeEntireDisk {
        disk: DiskInfo,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemField {
    Hostname,
    Username,
    Password,
    Timezone,
    Snapper,
    LimineTimeout,
    Continue,
}

impl SystemField {
    pub const ALL: [SystemField; 7] = [
        Self::Hostname,
        Self::Username,
        Self::Password,
        Self::Timezone,
        Self::Snapper,
        Self::LimineTimeout,
        Self::Continue,
    ];
}

#[derive(Debug, Clone)]
pub enum Modal {
    ConfirmCancelInstall,
    ConfirmQuitRollback,
    ConfirmWipe { disk_path: String, size_bytes: u64 },
    ErrorBanner(String),
    Notice(String),
}

pub enum InstallMessage {
    Progress(f64, String),
    Log(String),
    Finished(Result<(), String>),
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
    pub gpu_cursor: usize,
    pub desktop_cursor: usize,
    pub desktop_filter: String,
    pub desktop_category_filter: Option<DesktopCategory>,
    pub editing_filter: bool,
    pub system_cursor: usize,
    pub editing_text: bool,
    pub tz_cursor: usize,
    pub modal: Option<Modal>,
    pub plan_cache: Vec<PlannedAction>,
    pub install_progress: f64,
    pub install_stage: String,
    pub install_logs: Vec<String>,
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
        let gpu_cursor = GpuChoice::ALL
            .iter()
            .position(|g| *g == suggested_gpu)
            .unwrap_or(0);
        let mut config = InstallConfig::default();
        config.firmware = probe.firmware;
        config.gpu = suggested_gpu;
        let target_options = build_target_options(&probe);
        if let Some(first_safe) = target_options
            .iter()
            .position(|o| matches!(o, TargetOption::UseFreeSpace { .. }))
        {
            if let Some(t) = option_to_target(&target_options[first_safe]) {
                config.target = Some(t);
            }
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
            gpu_cursor,
            desktop_cursor: 0,
            desktop_filter: String::new(),
            desktop_category_filter: None,
            editing_filter: false,
            system_cursor: 0,
            editing_text: false,
            tz_cursor: 0,
            modal: None,
            plan_cache: Vec::new(),
            install_progress: 0.0,
            install_stage: String::new(),
            install_logs: Vec::new(),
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
        self.refresh_plan();
    }

    pub fn refresh_plan(&mut self) {
        self.plan_cache = build_plan(&self.config);
    }

    pub fn filtered_desktop_indices(&self) -> Vec<usize> {
        let q = self.desktop_filter.trim().to_lowercase();
        DESKTOPS
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                if let Some(cat) = self.desktop_category_filter {
                    if d.category != cat {
                        return false;
                    }
                }
                if q.is_empty() {
                    true
                } else {
                    d.name.to_lowercase().contains(&q)
                        || d.category.label().to_lowercase().contains(&q)
                }
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn apply_current_target(&mut self) -> Result<(), String> {
        let Some(opt) = self.target_options.get(self.target_cursor).cloned() else {
            return Err("No selectable disk found".to_string());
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
            other => {
                let target = option_to_target(&other)
                    .ok_or_else(|| "Selected option cannot be used directly".to_string())?;
                validate_target(&target)?;
                self.config.target = Some(target);
                self.refresh_plan();
                self.screen = Screen::Kernel;
                Ok(())
            }
        }
    }

    pub fn validate_system_fields(&self) -> Result<(), String> {
        let h = self.config.hostname.trim();
        if h.is_empty() || !h.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err("Hostname: ASCII letters, digits, hyphens only".to_string());
        }
        let u = self.config.username.trim();
        if u.is_empty()
            || !u
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            return Err("Username: lowercase ASCII, digits, _ or - only".to_string());
        }
        if self.config.password.len() < 4 {
            return Err("Password must be at least 4 characters".to_string());
        }
        Ok(())
    }

    pub fn request_cancel_install(&mut self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.install_cancelled = true;
    }

    pub fn move_up(&mut self) {
        match self.screen {
            Screen::Language => {
                if self.lang_cursor > 0 {
                    self.lang_cursor -= 1;
                }
            }
            Screen::Disk => {
                if self.target_cursor > 0 {
                    self.target_cursor -= 1;
                }
            }
            Screen::Kernel => {
                if self.kernel_cursor > 0 {
                    self.kernel_cursor -= 1;
                }
            }
            Screen::Gpu => {
                if self.gpu_cursor > 0 {
                    self.gpu_cursor -= 1;
                }
            }
            Screen::Desktop => {
                if self.desktop_cursor > 0 {
                    self.desktop_cursor -= 1;
                }
            }
            Screen::Account => {
                if self.system_cursor > 0 {
                    self.system_cursor -= 1;
                }
            }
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
            Screen::Gpu => {
                if self.gpu_cursor + 1 < GpuChoice::ALL.len() {
                    self.gpu_cursor += 1;
                }
            }
            Screen::Desktop => {
                let len = self.filtered_desktop_indices().len();
                if len > 0 && self.desktop_cursor + 1 < len {
                    self.desktop_cursor += 1;
                }
            }
            Screen::Account => {
                if self.system_cursor + 1 < SystemField::ALL.len() {
                    self.system_cursor += 1;
                }
            }
            _ => {}
        }
    }

    pub fn go_back(&mut self) {
        self.editing_text = false;
        self.editing_filter = false;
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
            Screen::Gpu => self.screen = Screen::Kernel,
            Screen::Desktop => self.screen = Screen::Gpu,
            Screen::Account => self.screen = Screen::Desktop,
            Screen::Confirm => self.screen = Screen::Account,
            Screen::Installing => self.modal = Some(Modal::ConfirmCancelInstall),
            Screen::Done => self.should_quit = true,
        }
    }

    pub fn advance(&mut self) {
        match self.screen {
            Screen::Language => {
                self.lang = UiLang::ALL[self.lang_cursor];
                self.screen = Screen::Disk;
            }
            Screen::Disk => {
                if let Err(e) = self.apply_current_target() {
                    self.modal = Some(Modal::ErrorBanner(e));
                }
            }
            Screen::Kernel => {
                self.config.kernel = KernelChoice::ALL[self.kernel_cursor];
                self.refresh_plan();
                self.screen = Screen::Gpu;
            }
            Screen::Gpu => {
                self.config.gpu = GpuChoice::ALL[self.gpu_cursor];
                self.refresh_plan();
                self.screen = Screen::Desktop;
            }
            Screen::Desktop => {
                let indices = self.filtered_desktop_indices();
                if let Some(&idx) = indices.get(self.desktop_cursor) {
                    self.config.desktop_id = DESKTOPS[idx].id.to_string();
                }
                self.refresh_plan();
                self.screen = Screen::Account;
            }
            Screen::Account => {
                if let Err(e) = self.validate_system_fields() {
                    self.modal = Some(Modal::ErrorBanner(e));
                } else {
                    self.refresh_plan();
                    self.screen = Screen::Confirm;
                }
            }
            Screen::Confirm => {
                self.cancel_flag.store(false, Ordering::SeqCst);
                self.install_logs.clear();
                self.install_progress = 0.0;
                self.install_error = None;
                self.install_cancelled = false;
                self.install_done_ok = false;
                self.screen = Screen::Installing;
                self.start_install_requested = true;
            }
            Screen::Installing => {}
            Screen::Done => self.should_quit = true,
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
        let existing_esp = disk
            .partitions
            .iter()
            .find(|p| p.is_esp && win_esp.as_deref() != Some(&p.path))
            .or_else(|| disk.partitions.iter().find(|p| p.is_esp))
            .map(|p| p.path.clone());
        for p in &disk.partitions {
            let safe_linux = !p.is_esp
                && !p.is_windows
                && !p.is_windows_recovery
                && p.fstype != "ntfs"
                && p.fstype != "vfat";
            if safe_linux && p.size_bytes >= MIN_ROOT_BYTES {
                opts.push(TargetOption::UseCustomPartition {
                    disk: disk.clone(),
                    root_partition: p.path.clone(),
                    efi_partition: existing_esp.clone(),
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
        } => Some(InstallTargetMode::CustomPartitioned {
            disk_path: disk.path.clone(),
            root_partition: root_partition.clone(),
            efi_partition: efi_partition.clone(),
            format_efi: false,
            windows_esp: disk.windows.as_ref().and_then(|w| w.esp_partition.clone()),
            windows_disk: disk.windows.as_ref().map(|w| w.disk_path.clone()),
        }),
        TargetOption::LaunchCfdisk { .. } => None,
    }
}
