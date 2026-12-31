use crate::catalog::{DESKTOPS, base_packages, find_desktop, gpu_packages};
use crate::disk::{
    BTRFS_OPTS, PreparedStorage, RollbackStack, build_plan, partition_path_for_number,
    validate_target,
};
use crate::i18n::{UiLang, strings};
use crate::install::{
    BootMeta, generate_fastfetch_config, generate_fstab, generate_limine_conf, generate_os_release,
};
use crate::mirror::{extract_mirrors_from_mirrorlist, render_mirrorlist, RankedMirror};
use crate::model::{
    FirmwareMode, GpuChoice, InstallConfig, InstallTargetMode, KernelChoice, OS_NAME,
    PartitionInfo, RollbackAction,
};
use crate::probe::{
    compute_free_regions, detect_windows_on_disk, parse_lspci_gpus, parse_partition_number,
    suggest_gpu_choice,
};
use std::fs;
use std::path::PathBuf;

#[test]
fn detects_unallocated_gaps_accurately() {
    let gib = 1024 * 1024 * 1024u64;
    let disk_size = 500 * gib;
    let spans = vec![
        (1024 * 1024, 101 * 1024 * 1024),
        (102 * 1024 * 1024, 250 * gib),
    ];
    let gaps = compute_free_regions(
        "/dev/nvme0n1",
        disk_size,
        "gpt",
        512,
        &spans,
        1024 * 1024,
        disk_size - 1024 * 1024,
    );
    assert_eq!(gaps.len(), 1);
    assert!(gaps[0].size_bytes > 249 * gib);
}

#[test]
fn detects_windows_dualboot_without_touching_esp() {
    let parts = vec![
        PartitionInfo {
            path: "/dev/nvme0n1p1".to_string(),
            number: Some(1),
            start_bytes: 0,
            end_bytes: 100 * 1024 * 1024,
            size_bytes: 100 * 1024 * 1024,
            fstype: "vfat".to_string(),
            label: "ESP".to_string(),
            part_type: "c12a7328-f81f-11d2-ba4b-00a0c93ec93b".to_string(),
            mountpoint: String::new(),
            is_esp: true,
            is_windows: false,
            is_windows_recovery: false,
        },
        PartitionInfo {
            path: "/dev/nvme0n1p3".to_string(),
            number: Some(3),
            start_bytes: 120 * 1024 * 1024,
            end_bytes: 200 * 1024 * 1024 * 1024,
            size_bytes: 199 * 1024 * 1024 * 1024,
            fstype: "ntfs".to_string(),
            label: "Windows".to_string(),
            part_type: "ebd0a0a2-b9e5-4433-87c0-68b6b72699c7".to_string(),
            mountpoint: String::new(),
            is_esp: false,
            is_windows: true,
            is_windows_recovery: false,
        },
    ];
    let win =
        detect_windows_on_disk("/dev/nvme0n1", "gpt", &parts, FirmwareMode::Uefi, false).unwrap();
    assert_eq!(win.ntfs_partition, "/dev/nvme0n1p3");
    assert_eq!(win.esp_partition.as_deref(), Some("/dev/nvme0n1p1"));
    assert_eq!(win.boot_mode, FirmwareMode::Uefi);
    assert!(win.has_efi_bootmgr);
}

#[test]
fn detects_hybrid_gpu_from_lspci() {
    let sample = "00:02.0 VGA compatible controller [0300]: Intel Corporation Alder Lake-P [8086:46a6]\n01:00.0 3D controller [0302]: NVIDIA Corporation GA107M [10de:25a2]\n";
    let gpus = parse_lspci_gpus(sample);
    assert_eq!(gpus.len(), 2);
    assert_eq!(suggest_gpu_choice(&gpus), GpuChoice::HybridIntelNvidia);
}

#[test]
fn intel_corporation_string_is_not_misdetected_as_amd() {
    let line = "00:02.0 VGA compatible controller [0300]: Intel Corporation UHD Graphics 770 [8086:4680]";
    let gpus = parse_lspci_gpus(line);
    assert_eq!(gpus.len(), 1);
    assert_eq!(gpus[0].vendor, "Intel");
    assert_eq!(gpus[0].recommended, GpuChoice::IntelModern);
}

#[test]
fn limine_config_uses_kyokailinux_zstd3_monochrome_and_windows_chainload() {
    let meta = BootMeta {
        kernel_vmlinuz: "vmlinuz-linux".to_string(),
        kernel_initramfs: "initramfs-linux.img".to_string(),
        root_uuid: "abcd-1234".to_string(),
        cpu_ucode: Some("amd-ucode.img".to_string()),
        extra_cmdline: String::new(),
        windows_esp_partuuid: Some("win-part-guid".to_string()),
        timeout_secs: 5,
        enable_snapper: true,
    };
    let conf = generate_limine_conf(&meta);
    assert!(conf.contains("interface_branding: KyokaiLinux"));
    assert!(conf.contains("interface_branding_colour: e5e5e5"));
    assert!(conf.contains("compress=zstd:3"));
    assert!(conf.contains("protocol: linux"));
    assert!(conf.contains("protocol: efi_chainload"));
    assert!(conf.contains("uuid(win-part-guid):/EFI/Microsoft/Boot/bootmgfw.efi"));
    assert!(conf.contains("amd-ucode.img"));
    assert!(!conf.contains('#'));
}

#[test]
fn fstab_uses_btrfs_zstd3_on_every_subvolume() {
    let st = PreparedStorage {
        root_partition: "/dev/vda2".to_string(),
        root_uuid: "root-uuid".to_string(),
        boot_partition: "/dev/vda1".to_string(),
        boot_uuid: "BOOT-1234".to_string(),
        boot_partuuid: "boot-part".to_string(),
        windows_esp_partuuid: None,
        shared_esp: false,
        disk_path: "/dev/vda".to_string(),
    };
    let fstab = generate_fstab(&st, true);
    assert!(fstab.contains(&format!("subvol=@,{}", BTRFS_OPTS)));
    assert!(fstab.contains(&format!("subvol=@home,{}", BTRFS_OPTS)));
    assert!(fstab.contains(&format!("subvol=@log,{}", BTRFS_OPTS)));
    assert!(fstab.contains(&format!("subvol=@pkg,{}", BTRFS_OPTS)));
    assert!(fstab.contains(&format!("subvol=@snapshots,{}", BTRFS_OPTS)));
    assert!(fstab.contains("tmpfs /tmp"));
}

#[test]
fn rollback_executes_lifo_and_cleans_created_files() {
    let tmp = std::env::temp_dir().join("kyokai-test-rollback");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let f1 = tmp.join("a.txt");
    fs::write(&f1, "temp").unwrap();
    let mut stack = RollbackStack::new();
    stack.push(RollbackAction::RemoveDirIfCreated { path: tmp.clone() });
    stack.push(RollbackAction::RemoveFileIfCreated { path: f1.clone() });
    let mut order = Vec::new();
    let mut log = |m: String| order.push(m);
    let errs = stack.rollback_all(false, &mut log);
    assert!(errs.is_empty());
    assert!(!f1.exists());
    assert!(!tmp.exists());
    assert!(order[0].contains("a.txt"));
    assert!(order[1].contains("kyokai-test-rollback"));
}

#[test]
fn plan_marks_free_space_windows_safe_and_non_destructive() {
    let mut cfg = InstallConfig::default();
    cfg.target = Some(InstallTargetMode::UseFreeSpace {
        disk_path: "/dev/nvme0n1".to_string(),
        start_bytes: 100 * 1024 * 1024 * 1024,
        end_bytes: 200 * 1024 * 1024 * 1024,
        size_bytes: 100 * 1024 * 1024 * 1024,
        existing_esp: Some("/dev/nvme0n1p1".to_string()),
        windows_esp: Some("/dev/nvme0n1p1".to_string()),
        windows_disk: Some("/dev/nvme0n1".to_string()),
    });
    assert!(validate_target(cfg.target.as_ref().unwrap()).is_ok());
    let plan = build_plan(&cfg);
    assert!(plan.iter().all(|s| !s.destructive));
    assert!(plan.iter().any(|s| s.detail.contains("untouched")));
}

#[test]
fn desktop_catalog_and_base_optimizations_are_present() {
    assert!(DESKTOPS.len() >= 30);
    let mut ids = std::collections::HashSet::new();
    for d in DESKTOPS {
        assert!(ids.insert(d.id), "duplicate id {}", d.id);
    }
    assert_eq!(find_desktop("hyprland").display_manager, Some("greetd"));
    let base = base_packages(KernelChoice::Linux, "amd", true, true);
    assert!(base.contains(&"pipewire"));
    assert!(base.contains(&"limine"));
    assert!(base.contains(&"earlyoom"));
    assert!(base.contains(&"irqbalance"));
    assert!(base.contains(&"ananicy-cpp"));
    assert!(base.contains(&"wqy-microhei"));
    assert!(gpu_packages(GpuChoice::NvidiaOpen, KernelChoice::LinuxZen).contains(&"nvidia-open-dkms"));
}

#[test]
fn mirror_parser_and_renderer_work() {
    let raw = "Server = https://geo.mirror.pkgbuild.com/$repo/os/$arch\nServer = http://insecure.example/$repo/os/$arch\nServer = https://fastly.mirror.pkgbuild.com/$repo/os/$arch\n";
    let extracted = extract_mirrors_from_mirrorlist(raw);
    assert_eq!(extracted.len(), 2);
    let rendered = render_mirrorlist(&[RankedMirror {
        url: extracted[1].clone(),
        latency_ms: 42,
    }]);
    assert!(rendered.starts_with("Server = https://fastly.mirror.pkgbuild.com"));
}

#[test]
fn all_five_languages_are_populated() {
    for lang in UiLang::ALL {
        let s = strings(lang);
        assert!(!s.step_language.is_empty());
        assert!(!s.step_disk.is_empty());
        assert!(!s.step_confirm.is_empty());
        assert!(!s.done_ok.is_empty());
    }
}

#[test]
fn branding_and_partition_helpers_are_exact() {
    assert_eq!(OS_NAME, "KyokaiLinux");
    assert!(generate_os_release().contains("NAME=\"KyokaiLinux\""));
    assert!(generate_fastfetch_config().contains("Kyōkai [境界]"));
    assert_eq!(partition_path_for_number("/dev/nvme0n1", 3), "/dev/nvme0n1p3");
    assert_eq!(partition_path_for_number("/dev/sda", 2), "/dev/sda2");
    assert_eq!(parse_partition_number("/dev/nvme0n1p5"), Some(5));
    assert_eq!(parse_partition_number("/dev/vda1"), Some(1));
    let _: PathBuf = PathBuf::from("/tmp");
}

#[test]
fn dry_run_install_and_cancel_rollback_succeed() {
    let probe = crate::model::SystemProbe {
        firmware: FirmwareMode::Uefi,
        disks: vec![],
        gpus: vec![],
        cpu_vendor: "amd".to_string(),
        total_ram_mib: 8192,
        network_online: true,
        windows_hosts: vec![],
        timezones: vec!["UTC".to_string()],
    };
    let mut cfg = InstallConfig::default();
    cfg.target = Some(InstallTargetMode::WipeEntireDisk {
        disk_path: "/dev/vda".to_string(),
        size_bytes: 40 * 1024 * 1024 * 1024,
    });
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut rb = RollbackStack::new();
    let mut logs = Vec::new();
    let res = crate::install::run_install(
        &cfg,
        &probe,
        true,
        cancel,
        &mut rb,
        &mut |_, _| {},
        &mut |l| logs.push(l),
    );
    assert!(res.is_ok());
    assert!(rb.is_empty());
    assert!(logs.iter().any(|l| l.contains("compress=zstd:3")));
    let cancel_now = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut rb2 = RollbackStack::new();
    let res2 = crate::install::run_install(
        &cfg,
        &probe,
        true,
        cancel_now,
        &mut rb2,
        &mut |_, _| {},
        &mut |_| {},
    );
    assert!(res2.is_err());
}

#[test]
fn multiple_free_gaps_between_partitions_are_found() {
    let gib = 1024 * 1024 * 1024u64;
    let spans = vec![(10 * gib, 40 * gib), (80 * gib, 120 * gib)];
    let gaps = compute_free_regions("/dev/sda", 160 * gib, "gpt", 512, &spans, 1024 * 1024, 159 * gib);
    assert_eq!(gaps.len(), 3);
    assert!(gaps[0].size_bytes >= 9 * gib);
    assert!(gaps[1].size_bytes >= 39 * gib);
    assert!(gaps[2].size_bytes >= 38 * gib);
}

#[test]
fn tui_renders_all_centered_screens_in_every_language() {
    let probe = crate::model::SystemProbe {
        firmware: FirmwareMode::Uefi,
        disks: vec![crate::model::DiskInfo {
            path: "/dev/nvme0n1".to_string(),
            size_bytes: 500 * 1024 * 1024 * 1024,
            model: "NVMe Test".to_string(),
            transport: "nvme".to_string(),
            pt_type: "gpt".to_string(),
            sector_size: 512,
            partitions: vec![],
            free_regions: vec![crate::model::FreeSpaceRegion {
                disk_path: "/dev/nvme0n1".to_string(),
                start_bytes: 1024 * 1024,
                end_bytes: 200 * 1024 * 1024 * 1024,
                size_bytes: 199 * 1024 * 1024 * 1024,
            }],
            windows: None,
        }],
        gpus: vec![crate::model::GpuInfo {
            vendor: "AMD".to_string(),
            name: "Radeon RX Test".to_string(),
            slot: "03:00.0".to_string(),
            recommended: GpuChoice::Amd,
        }],
        cpu_vendor: "amd".to_string(),
        total_ram_mib: 16384,
        network_online: true,
        windows_hosts: vec![],
        timezones: vec!["UTC".to_string()],
    };
    for lang in UiLang::ALL {
        for (w, h) in [(80u16, 24u16), (120u16, 36u16)] {
            let mut app = crate::state::App::new(probe.clone(), true);
            app.lang = lang;
            let screens = [
                crate::state::Screen::Language,
                crate::state::Screen::Disk,
                crate::state::Screen::Kernel,
                crate::state::Screen::Gpu,
                crate::state::Screen::Desktop,
                crate::state::Screen::Account,
                crate::state::Screen::Confirm,
                crate::state::Screen::Installing,
                crate::state::Screen::Done,
            ];
            for screen in screens {
                app.screen = screen;
                let backend = ratatui::backend::TestBackend::new(w, h);
                let mut terminal = ratatui::Terminal::new(backend).unwrap();
                terminal.draw(|f| crate::ui::draw(f, &app)).unwrap();
                if screen == crate::state::Screen::Language {
                    let buf = terminal.backend().buffer();
                    let mut dump = String::new();
                    for y in 0..buf.area.height {
                        for x in 0..buf.area.width {
                            dump.push_str(buf[(x, y)].symbol());
                        }
                        dump.push('\n');
                    }
                    assert!(dump.contains("KYOKAI INSTALL"));
                    assert!(dump.contains("English"));
                }
            }
        }
    }
}
