use crate::catalog::{
    DESKTOPS, base_packages, find_desktop, firmware_packages, gaming_packages, gpu_packages,
    resolve_desktop_plan, resolve_desktop_selection, resolve_gpu_packages,
};
use crate::desktop_cfg::*;
use crate::disk::{BTRFS_OPTS, PreparedStorage, RollbackStack, partition_path_for_number, validate_target};
use crate::i18n::{UiLang, strings};
use crate::install::{
    BootMeta, generate_fastfetch_config, generate_fastfetch_logo, generate_fstab,
    generate_limine_conf, generate_os_release,
};
use crate::mirror::{
    RankedMirror, extract_mirrors_from_mirrorlist, format_latency, parse_curl_ping_ms,
    render_mirrorlist,
};
use crate::model::{
    FirmwareMode, GpuChoice, InstallConfig, InstallTargetMode, KernelChoice, NetworkStack, OS_NAME,
    PartitionInfo, RollbackAction,
};
use crate::probe::{
    compute_free_regions, detect_windows_on_disk, parse_lspci_gpus, parse_partition_number,
    suggest_gpu_choice,
};
use std::fs;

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
    let raw_32g = 32 * gib;
    let raw_gaps = compute_free_regions("/dev/vda", raw_32g, "none", 512, &[], 0, raw_32g);
    assert_eq!(raw_gaps.len(), 1);
    assert!(raw_gaps[0].end_bytes <= raw_32g - 1024 * 1024);
    let sgdisk_out = "Disk /dev/vda: 67108864 sectors, 32.0 GiB\nFirst usable sector is 34, last usable sector is 67108830\n";
    assert_eq!(crate::disk::parse_sgdisk_last_usable(sgdisk_out), Some(67_108_830));
    assert_ne!(crate::i18n::tz_region_label(UiLang::Ru, "Europe"), "Europe");
    let msc = crate::i18n::tz_city_label(UiLang::Ru, "Moscow");
    assert_ne!(msc, "Moscow");
    assert!(!msc.contains("Moscow"));
    let srt = crate::i18n::tz_city_label(UiLang::Ru, "Saratov");
    assert_ne!(srt, "Saratov");
    assert!(!srt.contains("Saratov"));
    assert!(!srt.contains('('));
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
    assert!(win.has_efi_bootmgr);
}

#[test]
fn multi_environment_selection_deduplicates_and_picks_one_dm() {
    let ids = vec!["hyprland".to_string(), "plasma".to_string(), "sway".to_string()];
    let ids_rev = vec!["sway".to_string(), "plasma".to_string(), "hyprland".to_string()];
    let (pkgs, dm, greetd_cmd) = resolve_desktop_selection(&ids);
    let plan_rev = resolve_desktop_plan(&ids_rev);
    assert_eq!(pkgs, plan_rev.packages);
    assert_eq!(dm, plan_rev.display_manager);
    assert_eq!(greetd_cmd, plan_rev.greetd_cmd);
    let plan_combo = resolve_desktop_plan(&ids);
    assert!(pkgs.contains(&"hyprland"));
    assert!(pkgs.contains(&"plasma-meta"));
    assert!(pkgs.contains(&"sway"));
    assert!(pkgs.contains(&"dolphin"));
    assert!(pkgs.contains(&"konsole"));
    assert!(pkgs.contains(&"fuzzel"));
    assert!(pkgs.contains(&"foot"));
    assert!(pkgs.contains(&"pcmanfm"));
    assert!(pkgs.contains(&"qt5-wayland"));
    assert!(pkgs.contains(&"qt6-wayland"));
    assert_eq!(plan_combo.wayland_terminal, "foot");
    assert_eq!(plan_combo.wayland_fm, "pcmanfm");
    assert!(plan_combo.has_full_de);
    assert!(plan_combo.has_minimal_wm);
    assert!(!plan_combo.has_kde_only);
    assert!(plan_combo.needs_shared_keyring);
    assert!(!pkgs.contains(&"kitty"));
    assert!(!pkgs.contains(&"wofi"));
    assert!(!pkgs.contains(&"greetd"));
    assert_eq!(pkgs.iter().filter(|p| **p == "waybar").count(), 1);
    assert_eq!(dm, Some("sddm"));
    assert_eq!(greetd_cmd, Some("Hyprland"));

    let kde_only = resolve_desktop_plan(&["plasma".to_string()]);
    assert!(kde_only.has_kde_only);
    assert!(!kde_only.needs_shared_keyring);
    assert!(kde_only.needs_qt_wayland);

    let wm_only = resolve_desktop_plan(&["hyprland".to_string(), "labwc".to_string()]);
    assert_eq!(wm_only.wayland_terminal, "foot");
    assert_eq!(wm_only.wayland_fm, "pcmanfm");
    assert_eq!(wm_only.wayland_launcher, Some("fuzzel"));
    assert_eq!(wm_only.display_manager, Some("greetd"));
    assert!(!wm_only.needs_qt_wayland);
    assert!(!wm_only.packages.contains(&"qt5-wayland"));
    assert!(!wm_only.packages.contains(&"qt6-wayland"));
    assert!(wm_only.packages.contains(&"polkit-gnome"));
    assert!(wm_only.packages.contains(&"mako"));
    assert!(wm_only.packages.contains(&"swaybg"));
    assert!(!wm_only.packages.contains(&"wofi"));
    assert!(!wm_only.packages.contains(&"kitty"));
    assert!(!wm_only.packages.contains(&"alacritty"));

    let mixed = resolve_desktop_plan(&["labwc".to_string(), "i3".to_string()]);
    let mixed_rev = resolve_desktop_plan(&["i3".to_string(), "labwc".to_string()]);
    assert_eq!(mixed.packages, mixed_rev.packages);
    assert_eq!(mixed.wayland_terminal, "foot");
    assert_eq!(mixed.x11_terminal, "alacritty");
    assert!(mixed.packages.contains(&"foot"));
    assert!(mixed.packages.contains(&"alacritty"));
    assert!(mixed.packages.contains(&"xorg-setxkbmap"));
    assert_eq!(mixed.x11_launcher, Some("rofi"));
    assert_eq!(mixed.wayland_launcher, Some("fuzzel"));
}

#[test]
fn detects_hybrid_and_intel_gpus_correctly() {
    let hybrid = "00:02.0 VGA compatible controller [0300]: Intel Corporation Alder Lake-P [8086:46a6]\n01:00.0 3D controller [0302]: NVIDIA Corporation GA107M [10de:25a2]\n";
    let gpus = parse_lspci_gpus(hybrid);
    assert_eq!(suggest_gpu_choice(&gpus), GpuChoice::HybridIntelNvidia);
    let pascal = "01:00.0 VGA compatible controller [0300]: NVIDIA Corporation GP106 [GeForce GTX 1060 6GB] [10de:1c03]";
    assert_eq!(suggest_gpu_choice(&parse_lspci_gpus(pascal)), GpuChoice::NvidiaNouveau);
    let intel_old = "00:02.0 VGA compatible controller [0300]: Intel Corporation Haswell-ULT Integrated Graphics Controller HD Graphics 4400 [8086:0a16]";
    assert_eq!(suggest_gpu_choice(&parse_lspci_gpus(intel_old)), GpuChoice::IntelLegacy);
    let intel = "00:02.0 VGA compatible controller [0300]: Intel Corporation UHD Graphics 770 [8086:4680]";
    let g2 = parse_lspci_gpus(intel);
    assert_eq!(g2[0].vendor, "Intel");
}

#[test]
fn limine_config_hides_green_help_and_uses_monochrome() {
    let meta = BootMeta {
        kernel_vmlinuz: "vmlinuz-linux".to_string(),
        kernel_initramfs: "initramfs-linux.img".to_string(),
        root_uuid: "abcd-1234".to_string(),
        cpu_ucode: Some("amd-ucode.img".to_string()),
        extra_cmdline: String::new(),
        windows_esp_partuuid: Some("win-part-guid".to_string()),
        timeout_secs: 3,
        enable_snapper: true,
    };
    let conf = generate_limine_conf(&meta, true);
    assert!(conf.contains("interface_branding: KyokaiLinux"));
    assert!(conf.contains("interface_help_hidden: yes"));
    assert!(conf.contains("interface_help_colour: 888888"));
    assert!(conf.contains("RAM rescue shell"));
    assert!(conf.contains("vmlinuz-linux-lts"));
    assert!(conf.contains("compress=zstd:3"));
    assert!(conf.contains("protocol: efi_chainload"));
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
    let fstab = generate_fstab(&st, true, 16384);
    assert!(fstab.contains(&format!("subvol=@,{}", BTRFS_OPTS)));
    assert!(fstab.contains(&format!("subvol=@home,{}", BTRFS_OPTS)));
    assert!(fstab.contains(&format!("subvol=@log,{}", BTRFS_OPTS)));
    assert!(fstab.contains(&format!("subvol=@pkg,{}", BTRFS_OPTS)));
    assert!(fstab.contains(&format!("subvol=@snapshots,{}", BTRFS_OPTS)));
    assert!(fstab.contains("size=4096M"));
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
    assert!(stack.rollback_all(false, &mut log).is_empty());
    assert!(!f1.exists());
    assert!(!tmp.exists());
}

#[test]
fn mirror_parser_and_renderer_work() {
    let raw = "Server = https://mirror.yandex.ru/archlinux/$repo/os/$arch\nServer = https://geo.mirror.pkgbuild.com/$repo/os/$arch\n";
    let list = extract_mirrors_from_mirrorlist(raw);
    assert_eq!(list.len(), 2);
    assert_eq!(parse_curl_ping_ms("200 0.042"), Some(42));
    assert_eq!(parse_curl_ping_ms("404 0.015"), None);
    assert_eq!(format_latency(42), "42 ms");
    assert_eq!(kyokai_installer::format_speed(8_388_608), "8.0 MB/s");
    let out = render_mirrorlist(&[RankedMirror {
        url: list[0].clone(),
        speed_bps: 0,
        latency_ms: 42,
    }]);
    assert!(out.starts_with("Server = https://mirror.yandex.ru"));
}

#[test]
fn cachyos_kernel_and_timezone_split_work() {
    assert!(KernelChoice::ALL.contains(&KernelChoice::LinuxCachyos));
    assert_eq!(KernelChoice::LinuxCachyos.vmlinuz(), "vmlinuz-linux-cachyos");
    assert!(
        gpu_packages(GpuChoice::NvidiaOpen, KernelChoice::LinuxCachyos)
            .contains(&"linux-cachyos-nvidia-open")
    );
    assert!(
        base_packages(KernelChoice::LinuxCachyos, "intel", true, true, NetworkStack::SystemdNetworkdIwd)
            .contains(&"cachyos-keyring")
    );
    assert!(
        base_packages(KernelChoice::Linux, "intel", false, false, NetworkStack::SystemdNetworkdIwd)
            .contains(&"iwd")
    );
    assert!(
        gaming_packages(GpuChoice::NvidiaOpen, KernelChoice::LinuxCachyos)
            .contains(&"scx-scheds")
    );
    assert!(
        gaming_packages(GpuChoice::NvidiaOpen, KernelChoice::Linux)
            .contains(&"lib32-nvidia-utils")
    );
    assert!(
        gaming_packages(GpuChoice::NvidiaOpen, KernelChoice::Linux)
            .contains(&"steam")
    );
    assert!(
        gaming_packages(GpuChoice::QemuVirtio, KernelChoice::Linux)
            .contains(&"lib32-vulkan-swrast")
    );
    assert!(
        gaming_packages(GpuChoice::NvidiaNouveau, KernelChoice::Linux)
            .contains(&"lib32-vulkan-nouveau")
    );
    assert!(crate::install::generate_pacman_conf(true, true).contains("[cachyos]"));
    assert!(crate::install::generate_pacman_conf(false, true).contains("[multilib]"));
    assert!(!crate::install::generate_pacman_conf(false, false).contains("[cachyos]"));
    assert!(crate::install::generate_bootspace_hook().contains("AbortOnFail"));
    let probe = crate::model::SystemProbe {
        firmware: FirmwareMode::Uefi,
        disks: vec![],
        gpus: vec![],
        cpu_vendor: "intel".to_string(),
        total_ram_mib: 16384,
        network_online: true,
        windows_hosts: vec![],
        timezones: vec![
            "UTC".to_string(),
            "Asia/Tokyo".to_string(),
            "Europe/Moscow".to_string(),
            "Europe/Berlin".to_string(),
        ],
    };
    let app = crate::state::App::new(probe, true);
    assert_eq!(
        app.timezone_regions(),
        vec!["Asia".to_string(), "Europe".to_string(), "UTC".to_string()]
    );
    assert_eq!(
        app.timezone_cities("Europe"),
        vec!["Berlin".to_string(), "Moscow".to_string()]
    );
    let mut gapp = crate::state::App::new(
        crate::model::SystemProbe {
            firmware: FirmwareMode::Uefi,
            disks: vec![],
            gpus: parse_lspci_gpus(
                "01:00.0 VGA compatible controller [0300]: NVIDIA Corporation GA106 [GeForce RTX 3060] [10de:2503]",
            ),
            cpu_vendor: "intel".to_string(),
            total_ram_mib: 16384,
            network_online: true,
            windows_hosts: vec![],
            timezones: vec!["UTC".to_string()],
        },
        true,
    );
    assert_eq!(gapp.selected_gpu_vendor, crate::model::GpuVendor::Nvidia);
    gapp.screen = crate::state::Screen::Kernel;
    gapp.kernel_cursor = 0;
    gapp.advance();
    assert_eq!(gapp.screen, crate::state::Screen::LtsBackup);
    gapp.advance();
    assert_eq!(gapp.screen, crate::state::Screen::GpuVendor);
    gapp.advance();
    assert_eq!(gapp.screen, crate::state::Screen::Gpu);
    assert_eq!(
        gapp.selected_gpu_vendor.choices(),
        &[GpuChoice::NvidiaOpen, GpuChoice::NvidiaNouveau]
    );
    gapp.advance();
    assert_eq!(gapp.config.gpu, GpuChoice::NvidiaOpen);
    assert_eq!(gapp.screen, crate::state::Screen::Environment);
    gapp.go_back();
    assert_eq!(gapp.screen, crate::state::Screen::Gpu);
    gapp.go_back();
    assert_eq!(gapp.screen, crate::state::Screen::GpuVendor);
}

#[test]
fn desktop_catalog_branding_and_languages_are_valid() {
    assert!(DESKTOPS.len() >= 30);
    assert_eq!(find_desktop("hyprland").display_manager, Some("greetd"));
    let base = base_packages(KernelChoice::Linux, "amd", true, true, NetworkStack::NetworkManager);
    assert!(base.contains(&"mkinitcpio"));
    assert!(base.contains(&"gnome-keyring"));
    assert!(base.contains(&"libsecret"));
    assert!(base.contains(&"xdg-user-dirs"));
    assert!(base.contains(&"xdg-desktop-portal-gtk"));
    assert!(base.contains(&"pipewire"));
    assert!(!base.contains(&"pavucontrol"));
    assert!(!base.contains(&"noto-fonts"));
    assert!(!base.contains(&"ttf-jetbrains-mono-nerd"));
    assert!(!base.contains(&"qt5-wayland"));
    assert!(!base.contains(&"qt6-wayland"));
    assert!(base.contains(&"earlyoom"));
    assert!(base.contains(&"nftables"));
    assert_eq!(firmware_packages(GpuChoice::QemuVirtio), vec!["linux-firmware-whence"]);
    assert!(firmware_packages(GpuChoice::Amd).contains(&"linux-firmware-amdgpu"));
    assert!(firmware_packages(GpuChoice::Amd).contains(&"linux-firmware-broadcom"));
    assert!(firmware_packages(GpuChoice::Amd).contains(&"linux-firmware-cirrus"));
    assert!(firmware_packages(GpuChoice::IntelModern).contains(&"linux-firmware-broadcom"));
    assert!(!firmware_packages(GpuChoice::Amd).contains(&"linux-firmware-nvidia"));
    let tty_base = base_packages(KernelChoice::Linux, "amd", false, false, NetworkStack::SystemdNetworkdIwd);
    assert!(tty_base.contains(&"mkinitcpio"));
    assert!(!tty_base.contains(&"pipewire"));
    assert!(!tty_base.contains(&"sof-firmware"));
    assert!(!tty_base.contains(&"alsa-utils"));
    assert!(!tty_base.contains(&"wqy-microhei"));
    assert!(!tty_base.contains(&"gnome-keyring"));
    let greetd = crate::install::generate_greetd_config(Some("labwc"));
    assert!(greetd.contains("--sessions /usr/share/wayland-sessions"));
    assert!(greetd.contains("--xsessions /usr/share/xsessions"));
    assert!(greetd.contains("--remember-session"));
    let rc = generate_labwc_rc("foot", "pcmanfm", Some("fuzzel"));
    assert!(rc.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(rc.contains("W-Return"));
    assert!(rc.contains("W-b"));
    assert!(rc.contains("W-q"));
    assert!(rc.contains("W-f"));
    assert!(rc.contains("command=\"foot\""));
    assert!(rc.contains("command=\"/usr/local/bin/kyokai-browser\""));
    assert!(rc.contains("command=\"pcmanfm\""));
    assert!(rc.contains("command=\"fuzzel\""));
    assert!(rc.contains("root-menu"));
    assert!(rc.contains("<number>3</number>"));
    assert!(rc.contains("GoToDesktop"));
    assert!(rc.contains("W-1"));
    let menu = generate_labwc_menu("foot");
    assert!(menu.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(menu.contains("id=\"root-menu\""));
    assert!(menu.contains("label=\"Terminal\""));
    assert!(menu.contains("label=\"Reconfigure\""));
    assert!(menu.contains("label=\"Exit\""));
    assert!(!menu.contains("(foot)"));
    assert!(!menu.contains("Screenshot"));
    assert!(generate_labwc_environment(UiLang::Ru, true).contains("XKB_DEFAULT_LAYOUT=us,ru"));
    assert!(!generate_labwc_environment(UiLang::En, false).contains("GTK_THEME"));
    assert!(locale_gen_for(UiLang::Ru).contains("ru_RU.UTF-8"));
    assert!(locale_conf_for(UiLang::Ru).contains("LANG=ru_RU.UTF-8"));
    assert!(vconsole_conf_for(UiLang::Ru).contains("FONT=latarcyrheb-sun16"));
    assert!(!vconsole_conf_for(UiLang::En).contains("FONT="));
    assert!(generate_sway_config("foot", "pcmanfm", "fuzzel", true, UiLang::Ru).contains("include /etc/sway/config"));
    assert!(generate_niri_config("foot", "pcmanfm", "fuzzel", true, UiLang::Ru).contains("grp:alt_shift_toggle"));
    assert!(generate_i3_config("alacritty", "pcmanfm", "rofi", true, UiLang::Ru).contains("setxkbmap -layout us,ru"));
    assert_eq!(
        crate::install::parse_pacman_progress_line("downloading linux-7.3.9.arch1-1-x86_64.pkg.tar.zst..."),
        Some(("downloading", "linux-7.3.9.arch1-1-x86_64.pkg.tar.zst".to_string()))
    );
    assert_eq!(
        crate::install::parse_pacman_progress_line("(3/12) installing mkinitcpio..."),
        Some(("installing", "mkinitcpio".to_string()))
    );
    assert_eq!(
        crate::install::parse_pacman_total_pkgs("Packages (826) acl-2.4.0-1"),
        Some(826)
    );
    assert_eq!(
        crate::install::parse_pacman_total_pkgs("(12/826) installing bash..."),
        Some(826)
    );
    let hl = generate_hyprland_lua("foot", "pcmanfm", "fuzzel", true, true, UiLang::Ru);
    assert!(hl.contains("local terminal = \"foot\""));
    assert!(hl.contains("local fileManager = \"pcmanfm\""));
    assert!(hl.contains("local menu = \"fuzzel\""));
    assert!(hl.contains("kb_layout = \"us,ru\""));
    assert!(hl.contains("GTK_THEME"));
    assert!(hl.contains("gnome-keyring-daemon"));
    assert!(hl.contains("hl.on(\"hyprland.start\""));
    assert!(hl.contains("hl.bind(mainMod .. \" + Return\""));
    assert!(hl.contains("hl.bind(mainMod .. \" + B\""));
    assert!(hl.contains("hl.bind(mainMod .. \" + F\""));
    assert!(hl.contains("hl.bind(mainMod .. \" + Q\""));
    assert!(hl.contains("active_border"));
    assert!(hl.contains("waybar.jsonc"));
    assert!(hl.contains("mode = \"maximized\""));
    assert!(!hl.contains("autogenerated = true"));
    let hl_de = generate_hyprland_lua("foot", "pcmanfm", "fuzzel", true, false, UiLang::En);
    assert!(!hl_de.contains("GTK_THEME"));
    assert!(!hl_de.contains("gsettings set"));
    let hbar = generate_hypr_waybar_jsonc();
    assert!(hbar.contains("custom/apps"));
    assert!(hbar.contains("hyprland/workspaces"));
    assert!(hbar.contains("persistent-workspaces"));
    assert!(hbar.contains("CPU: {usage}%"));
    assert!(hbar.contains("RAM: {used:0.1f}/{total:0.1f}G ({percentage}%)"));
    assert!(!hbar.contains("pulseaudio"));
    assert!(!hbar.contains("network"));
    let lbar = generate_labwc_waybar_jsonc("fuzzel");
    assert!(lbar.contains("custom/apps"));
    assert!(lbar.contains("ext/workspaces"));
    assert!(lbar.contains("CPU: {usage}%"));
    assert!(lbar.contains("RAM: {used:0.1f}/{total:0.1f}G ({percentage}%)"));
    assert!(!lbar.contains("pulseaudio"));
    assert!(generate_gtk_settings().contains("Adwaita-dark"));
    assert!(generate_gtk_css().contains("#0f0f0f"));
    assert!(generate_mako_config().contains("#121212"));
    assert!(generate_browser_launcher_script().contains("chromium"));
    let fuzzel = generate_fuzzel_config();
    assert!(fuzzel.contains("background=101010f2"));
    let themerc = generate_labwc_themerc();
    assert!(themerc.contains("menu.items.bg.color: #121212"));
    let install_src = include_str!("install.rs");
    assert!(install_src.contains("KYOKAI_GROUPS="));
    assert!(!install_src.contains("useradd -m -G \"$GROUPS\""));
    assert!(install_src.contains("/etc/pacman.d/hooks/99-kyokai-limine.hook"));
    assert!(!install_src.contains("90-kyokai-limine.hook"));
    assert!(install_src.contains("mkinitcpio -P\\n\\\n/usr/local/bin/kyokai-ctl limine-sync"));
    assert!(install_src.contains("/etc/pam.d/cosmic-greeter"));
    assert!(install_src.contains("/etc/skel/.config/niri/config.kdl"));
    assert!(install_src.contains("/etc/skel/.config/i3/config"));
    assert!(install_src.contains("/etc/skel/.config/sway/config"));
    assert!(!install_src.contains("/etc/sway/config.d/90-kyokai-shared.conf"));
    assert!(crate::install::dm_enable_script("ly").contains("ly@tty2.service"));
    assert!(crate::install::generate_lowram_sysctl().contains("min_free_kbytes = 16384"));
    assert!(crate::install::generate_lowram_sysctl().contains("vfs_cache_pressure = 100"));
    assert_eq!(crate::model::ESP_SIZE_MIB, 1024);
    assert!(gpu_packages(GpuChoice::NvidiaOpen, KernelChoice::LinuxZen).contains(&"nvidia-open-dkms"));
    let zen_lts_nv = resolve_gpu_packages(GpuChoice::NvidiaOpen, KernelChoice::LinuxZen, true);
    assert!(zen_lts_nv.contains(&"nvidia-open-dkms"));
    assert!(zen_lts_nv.contains(&"linux-zen-headers"));
    assert!(zen_lts_nv.contains(&"linux-lts-headers"));
    assert!(!zen_lts_nv.contains(&"nvidia-open-lts"));
    assert!(!zen_lts_nv.contains(&"nvidia-open"));
    let std_lts_hyb = resolve_gpu_packages(GpuChoice::HybridIntelNvidia, KernelChoice::Linux, true);
    assert!(std_lts_hyb.contains(&"nvidia-open-dkms"));
    assert!(std_lts_hyb.contains(&"linux-headers"));
    assert!(std_lts_hyb.contains(&"linux-lts-headers"));
    assert!(std_lts_hyb.contains(&"vulkan-intel"));
    assert!(!std_lts_hyb.contains(&"nvidia-open-lts"));
    assert!(!std_lts_hyb.contains(&"nvidia-open"));
    let cachy_lts_nv = resolve_gpu_packages(GpuChoice::HybridAmdNvidia, KernelChoice::LinuxCachyos, true);
    assert!(cachy_lts_nv.contains(&"nvidia-open-dkms"));
    assert!(cachy_lts_nv.contains(&"linux-cachyos-headers"));
    assert!(cachy_lts_nv.contains(&"linux-lts-headers"));
    assert!(cachy_lts_nv.contains(&"vulkan-radeon"));
    assert!(!cachy_lts_nv.contains(&"linux-cachyos-nvidia-open"));
    assert!(!cachy_lts_nv.contains(&"nvidia-open-lts"));
    assert_eq!(OS_NAME, "KyokaiLinux");
    assert!(generate_os_release().contains("NAME=\"KyokaiLinux\""));
    let ff = generate_fastfetch_config();
    assert!(ff.contains("{host-name}@{user-name}"));
    assert!(ff.contains("\"OS Age\""));
    assert!(ff.contains("38;2;255;255;255"));
    assert!(!ff.contains("::"));
    assert!(!ff.contains("btrfs zstd:3"));
    assert!(!ff.contains("\"type\": \"separator\""));
    assert!(!ff.contains('─'));
    assert!(generate_fastfetch_logo().contains('⣿'));
    assert_eq!(partition_path_for_number("/dev/nvme0n1", 3), "/dev/nvme0n1p3");
    assert_eq!(parse_partition_number("/dev/vda1"), Some(1));
    for lang in UiLang::ALL {
        assert!(!strings(lang).step_summary.is_empty());
    }
}

#[test]
fn input_validation_trims_and_blocks_reserved_users() {
    let probe = crate::model::SystemProbe {
        firmware: FirmwareMode::Uefi,
        disks: vec![],
        gpus: vec![],
        cpu_vendor: "intel".to_string(),
        total_ram_mib: 8192,
        network_online: true,
        windows_hosts: vec![],
        timezones: vec!["UTC".to_string()],
    };
    let mut app = crate::state::App::new(probe, true);
    app.screen = crate::state::Screen::Username;
    app.config.username = "  root  ".to_string();
    app.advance();
    assert_eq!(app.screen, crate::state::Screen::Username);
    app.modal = None;
    app.config.username = "  lain  ".to_string();
    app.advance();
    assert_eq!(app.config.username, "lain");
    assert_eq!(app.screen, crate::state::Screen::Password);
    app.config.password = "\u{00e9}\u{00e9}".to_string();
    app.advance();
    assert_eq!(app.screen, crate::state::Screen::Password);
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
    let cfg = InstallConfig {
        desktop_ids: vec!["hyprland".to_string(), "i3".to_string()],
        selected_mirror_url: Some("https://mirror.yandex.ru/archlinux/$repo/os/$arch".to_string()),
        selected_mirror_latency_ms: Some(24),
        lang_code: "ru".to_string(),
        target: Some(InstallTargetMode::UseFreeSpace {
            disk_path: "/dev/vda".to_string(),
            start_bytes: 1024 * 1024,
            end_bytes: 40 * 1024 * 1024 * 1024,
            size_bytes: 39 * 1024 * 1024 * 1024,
            existing_esp: None,
            windows_esp: None,
            windows_disk: None,
        }),
        ..Default::default()
    };
    assert!(validate_target(cfg.target.as_ref().unwrap()).is_ok());
    let mut rb = RollbackStack::new();
    let mut steps = Vec::new();
    let mut last_stats = crate::state::InstallStats::default();
    let res = crate::install::run_install(
        &cfg,
        &probe,
        true,
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        &mut rb,
        &mut |_, _| {},
        &mut |l| steps.push(l),
        &mut |s| last_stats = s,
    );
    assert!(res.is_ok());
    assert!(steps.iter().any(|l| l.contains("mirror.yandex.ru")));
    assert!(!steps.iter().any(|l| l.starts_with("$ ")));
    assert!(last_stats.total_pkgs > 0);
    let mut rb2 = RollbackStack::new();
    assert!(crate::install::run_install(
        &cfg,
        &probe,
        true,
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
        &mut rb2,
        &mut |_, _| {},
        &mut |_| {},
        &mut |_| {},
    ).is_err());

    let mut esp_app = crate::state::App::new(probe, true);
    esp_app.target_options = vec![crate::state::TargetOption::UseCustomPartition {
        disk: crate::model::DiskInfo {
            path: "/dev/nvme0n1".to_string(),
            size_bytes: 200 * 1024 * 1024 * 1024,
            model: "Test".to_string(),
            transport: "nvme".to_string(),
            pt_type: "gpt".to_string(),
            sector_size: 512,
            partitions: vec![],
            free_regions: vec![],
            windows: None,
        },
        root_partition: "/dev/nvme0n1p4".to_string(),
        part_size_bytes: 60 * 1024 * 1024 * 1024,
        part_fstype: "ext4".to_string(),
        part_label: "linux".to_string(),
        efi_partition: None,
        format_efi: false,
    }];
    esp_app.target_cursor = 0;
    assert!(esp_app.apply_current_target().is_err());

    let custom_disk = crate::model::SystemProbe {
        firmware: FirmwareMode::Uefi,
        disks: vec![crate::model::DiskInfo {
            path: "/dev/nvme0n1".to_string(),
            size_bytes: 256 * 1024 * 1024 * 1024,
            model: "Test".to_string(),
            transport: "nvme".to_string(),
            pt_type: "gpt".to_string(),
            sector_size: 512,
            partitions: vec![
                PartitionInfo {
                    path: "/dev/nvme0n1p1".to_string(),
                    number: Some(1),
                    start_bytes: 0,
                    end_bytes: 512 * 1024 * 1024,
                    size_bytes: 512 * 1024 * 1024,
                    fstype: String::new(),
                    label: String::new(),
                    part_type: "ef00".to_string(),
                    mountpoint: String::new(),
                    is_esp: true,
                    is_windows: false,
                    is_windows_recovery: false,
                },
                PartitionInfo {
                    path: "/dev/nvme0n1p2".to_string(),
                    number: Some(2),
                    start_bytes: 512 * 1024 * 1024,
                    end_bytes: 40 * 1024 * 1024 * 1024,
                    size_bytes: 39 * 1024 * 1024 * 1024,
                    fstype: "exfat".to_string(),
                    label: "share".to_string(),
                    part_type: "8300".to_string(),
                    mountpoint: String::new(),
                    is_esp: false,
                    is_windows: false,
                    is_windows_recovery: false,
                },
                PartitionInfo {
                    path: "/dev/nvme0n1p3".to_string(),
                    number: Some(3),
                    start_bytes: 40 * 1024 * 1024 * 1024,
                    end_bytes: 80 * 1024 * 1024 * 1024,
                    size_bytes: 40 * 1024 * 1024 * 1024,
                    fstype: "ext4".to_string(),
                    label: "mounted".to_string(),
                    part_type: "8300".to_string(),
                    mountpoint: "/mnt/data".to_string(),
                    is_esp: false,
                    is_windows: false,
                    is_windows_recovery: false,
                },
                PartitionInfo {
                    path: "/dev/nvme0n1p4".to_string(),
                    number: Some(4),
                    start_bytes: 80 * 1024 * 1024 * 1024,
                    end_bytes: 160 * 1024 * 1024 * 1024,
                    size_bytes: 80 * 1024 * 1024 * 1024,
                    fstype: "ext4".to_string(),
                    label: "linux-root".to_string(),
                    part_type: "8300".to_string(),
                    mountpoint: String::new(),
                    is_esp: false,
                    is_windows: false,
                    is_windows_recovery: false,
                },
            ],
            free_regions: vec![],
            windows: None,
        }],
        gpus: vec![],
        cpu_vendor: "intel".to_string(),
        total_ram_mib: 8192,
        network_online: true,
        windows_hosts: vec![],
        timezones: vec!["UTC".to_string()],
    };
    let mut capp = crate::state::App::new(custom_disk, true);
    let custom_opts: Vec<_> = capp
        .target_options
        .iter()
        .filter_map(|o| match o {
            crate::state::TargetOption::UseCustomPartition {
                root_partition,
                format_efi,
                efi_partition,
                ..
            } => Some((root_partition.clone(), efi_partition.clone(), *format_efi)),
            _ => None,
        })
        .collect();
    assert_eq!(custom_opts.len(), 1);
    assert_eq!(custom_opts[0].0, "/dev/nvme0n1p4");
    assert_eq!(custom_opts[0].1.as_deref(), Some("/dev/nvme0n1p1"));
    assert!(custom_opts[0].2);
    capp.target_cursor = 0;
    assert!(capp.apply_current_target().is_ok());
    assert!(matches!(
        capp.modal,
        Some(crate::state::Modal::ConfirmFormatPartition { .. })
    ));
    assert!(crate::state::is_reserved_username("wheel"));
    assert!(crate::state::is_reserved_username("polkitd"));
    assert!(crate::state::is_reserved_username("alpm"));
    assert!(crate::state::is_reserved_username("sddm"));
    assert!(!crate::state::is_reserved_username("lain"));
}

#[test]
fn tui_renders_every_wizard_screen_centered_without_bottom_hints() {
    let probe = crate::model::SystemProbe {
        firmware: FirmwareMode::Uefi,
        disks: vec![crate::model::DiskInfo {
            path: "/dev/vda".to_string(),
            size_bytes: 40 * 1024 * 1024 * 1024,
            model: "Test".to_string(),
            transport: "virtio".to_string(),
            pt_type: "gpt".to_string(),
            sector_size: 512,
            partitions: vec![],
            free_regions: vec![crate::model::FreeSpaceRegion {
                disk_path: "/dev/vda".to_string(),
                start_bytes: 1024 * 1024,
                end_bytes: 39 * 1024 * 1024 * 1024,
                size_bytes: 38 * 1024 * 1024 * 1024,
            }],
            windows: None,
        }],
        gpus: vec![],
        cpu_vendor: "intel".to_string(),
        total_ram_mib: 4096,
        network_online: true,
        windows_hosts: vec![],
        timezones: vec![
            "UTC".to_string(),
            "Europe/Moscow".to_string(),
            "Europe/Berlin".to_string(),
            "Asia/Tokyo".to_string(),
        ],
    };
    let screens = [
        crate::state::Screen::Language,
        crate::state::Screen::Disk,
        crate::state::Screen::Kernel,
        crate::state::Screen::LtsBackup,
        crate::state::Screen::GpuVendor,
        crate::state::Screen::Gpu,
        crate::state::Screen::Environment,
        crate::state::Screen::Hostname,
        crate::state::Screen::Username,
        crate::state::Screen::Password,
        crate::state::Screen::TimezoneRegion,
        crate::state::Screen::TimezoneCity,
        crate::state::Screen::Snapshots,
        crate::state::Screen::Network,
        crate::state::Screen::Gaming,
        crate::state::Screen::Storage,
        crate::state::Screen::Mirror,
        crate::state::Screen::Summary,
        crate::state::Screen::Installing,
        crate::state::Screen::Done,
    ];
    for lang in UiLang::ALL {
        let mut app = crate::state::App::new(probe.clone(), true);
        app.lang = lang;
        app.selected_tz_region = "Europe".to_string();
        app.config.password = "secret12".to_string();
        for screen in screens {
            app.screen = screen;
            let backend = ratatui::backend::TestBackend::new(100, 32);
            let mut terminal = ratatui::Terminal::new(backend).unwrap();
            terminal.draw(|f| crate::ui::draw(f, &app)).unwrap();
            let buf = terminal.backend().buffer();
            let mut top_row = String::new();
            for x in 0..buf.area.width {
                top_row.push_str(buf[(x, 0)].symbol());
            }
            assert!(top_row.contains("kyokai install"));
            assert!(!top_row.contains("DRY-RUN"));
            if screen == crate::state::Screen::Environment {
                let mut full = String::new();
                for y in 0..buf.area.height {
                    for x in 0..buf.area.width {
                        full.push_str(buf[(x, y)].symbol());
                    }
                }
                assert!(!full.contains("[All]"));
            }
            if screen == crate::state::Screen::Installing {
                app.install_stats.total_pkgs = 500;
                app.install_stats.downloaded_pkgs = 120;
                app.install_stats.installed_pkgs = 45;
                app.install_stats.phase = "Installing packages".to_string();
                app.install_stats.current_item = "post-transaction hooks".to_string();
                app.install_steps = vec!["Preparing partitions and Btrfs layout".to_string()];
                terminal.draw(|f| crate::ui::draw(f, &app)).unwrap();
                let buf = terminal.backend().buffer();
                let mut full = String::new();
                for y in 0..buf.area.height {
                    for x in 0..buf.area.width {
                        full.push_str(buf[(x, y)].symbol());
                    }
                }
                assert!(!full.contains("kyokai-install.log"));
                assert!(!full.contains("sgdisk"));
                if lang == UiLang::Ru {
                    assert!(full.contains(strings(lang).inst_dl) && full.contains(strings(lang).inst_inst));
                    assert!(!full.contains("Installing packages"));
                    assert!(!full.contains("post-transaction hooks"));
                    assert!(!full.contains("Preparing partitions"));
                }
            }
        }
    }
}
