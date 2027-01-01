use crate::model::{DesktopCategory, DesktopEntry, GpuChoice, KernelChoice, NetworkStack};

pub const DESKTOPS: &[DesktopEntry] = &[
    DesktopEntry {
        id: "minimal-tty",
        name: "Minimal TTY",
        category: DesktopCategory::Minimal,
        packages: &[],
        display_manager: None,
        approx_mb: 0,
    },
    DesktopEntry {
        id: "hyprland",
        name: "Hyprland",
        category: DesktopCategory::WaylandCompositor,
        packages: &[
            "hyprland",
            "kitty",
            "waybar",
            "wofi",
            "xdg-desktop-portal-hyprland",
            "xdg-desktop-portal-gtk",
            "polkit-gnome",
            "greetd",
            "greetd-tuigreet",
        ],
        display_manager: Some("greetd"),
        approx_mb: 420,
    },
    DesktopEntry {
        id: "niri",
        name: "Niri",
        category: DesktopCategory::WaylandCompositor,
        packages: &[
            "niri",
            "alacritty",
            "waybar",
            "fuzzel",
            "xwayland-satellite",
            "xdg-desktop-portal-gtk",
            "polkit-gnome",
            "greetd",
            "greetd-tuigreet",
        ],
        display_manager: Some("greetd"),
        approx_mb: 340,
    },
    DesktopEntry {
        id: "sway",
        name: "Sway",
        category: DesktopCategory::WaylandCompositor,
        packages: &[
            "sway",
            "swaybg",
            "swayidle",
            "swaylock",
            "foot",
            "waybar",
            "wofi",
            "xdg-desktop-portal-wlr",
            "xdg-desktop-portal-gtk",
            "polkit-gnome",
            "greetd",
            "greetd-tuigreet",
        ],
        display_manager: Some("greetd"),
        approx_mb: 280,
    },
    DesktopEntry {
        id: "river",
        name: "River",
        category: DesktopCategory::WaylandCompositor,
        packages: &[
            "river",
            "foot",
            "waybar",
            "fuzzel",
            "xdg-desktop-portal-wlr",
            "greetd",
            "greetd-tuigreet",
        ],
        display_manager: Some("greetd"),
        approx_mb: 240,
    },
    DesktopEntry {
        id: "labwc",
        name: "Labwc",
        category: DesktopCategory::WaylandCompositor,
        packages: &[
            "labwc",
            "foot",
            "waybar",
            "fuzzel",
            "pcmanfm",
            "xdg-desktop-portal-wlr",
            "greetd",
            "greetd-tuigreet",
        ],
        display_manager: Some("greetd"),
        approx_mb: 230,
    },
    DesktopEntry {
        id: "wayfire",
        name: "Wayfire",
        category: DesktopCategory::WaylandCompositor,
        packages: &[
            "wayfire",
            "alacritty",
            "waybar",
            "wofi",
            "xdg-desktop-portal-wlr",
            "greetd",
            "greetd-tuigreet",
        ],
        display_manager: Some("greetd"),
        approx_mb: 310,
    },
    DesktopEntry {
        id: "cage",
        name: "Cage (Kiosk)",
        category: DesktopCategory::WaylandCompositor,
        packages: &["cage", "foot", "greetd", "greetd-tuigreet"],
        display_manager: Some("greetd"),
        approx_mb: 160,
    },
    DesktopEntry {
        id: "weston",
        name: "Weston",
        category: DesktopCategory::WaylandCompositor,
        packages: &["weston", "foot", "greetd", "greetd-tuigreet"],
        display_manager: Some("greetd"),
        approx_mb: 190,
    },
    DesktopEntry {
        id: "plasma",
        name: "KDE Plasma",
        category: DesktopCategory::DesktopEnvironment,
        packages: &["plasma-meta", "konsole", "dolphin", "sddm"],
        display_manager: Some("sddm"),
        approx_mb: 1450,
    },
    DesktopEntry {
        id: "gnome",
        name: "GNOME",
        category: DesktopCategory::DesktopEnvironment,
        packages: &["gnome", "gdm", "gnome-terminal"],
        display_manager: Some("gdm"),
        approx_mb: 1380,
    },
    DesktopEntry {
        id: "cosmic",
        name: "COSMIC",
        category: DesktopCategory::DesktopEnvironment,
        packages: &[
            "cosmic-session",
            "cosmic-terminal",
            "cosmic-files",
            "cosmic-greeter",
        ],
        display_manager: Some("cosmic-greeter"),
        approx_mb: 980,
    },
    DesktopEntry {
        id: "xfce",
        name: "Xfce",
        category: DesktopCategory::DesktopEnvironment,
        packages: &[
            "xfce4",
            "xfce4-goodies",
            "lightdm",
            "lightdm-gtk-greeter",
            "alacritty",
        ],
        display_manager: Some("lightdm"),
        approx_mb: 580,
    },
    DesktopEntry {
        id: "cinnamon",
        name: "Cinnamon",
        category: DesktopCategory::DesktopEnvironment,
        packages: &[
            "cinnamon",
            "nemo",
            "gnome-keyring",
            "lightdm",
            "lightdm-gtk-greeter",
            "alacritty",
        ],
        display_manager: Some("lightdm"),
        approx_mb: 720,
    },
    DesktopEntry {
        id: "mate",
        name: "MATE",
        category: DesktopCategory::DesktopEnvironment,
        packages: &[
            "mate",
            "mate-extra",
            "lightdm",
            "lightdm-gtk-greeter",
            "alacritty",
        ],
        display_manager: Some("lightdm"),
        approx_mb: 690,
    },
    DesktopEntry {
        id: "budgie",
        name: "Budgie",
        category: DesktopCategory::DesktopEnvironment,
        packages: &[
            "budgie-desktop",
            "budgie-desktop-view",
            "budgie-control-center",
            "lightdm",
            "lightdm-gtk-greeter",
            "alacritty",
        ],
        display_manager: Some("lightdm"),
        approx_mb: 640,
    },
    DesktopEntry {
        id: "lxqt",
        name: "LXQt",
        category: DesktopCategory::DesktopEnvironment,
        packages: &[
            "lxqt",
            "breeze-icons",
            "openbox",
            "sddm",
            "alacritty",
        ],
        display_manager: Some("sddm"),
        approx_mb: 480,
    },
    DesktopEntry {
        id: "lxde",
        name: "LXDE",
        category: DesktopCategory::DesktopEnvironment,
        packages: &[
            "lxde",
            "lightdm",
            "lightdm-gtk-greeter",
            "xorg-server",
        ],
        display_manager: Some("lightdm"),
        approx_mb: 320,
    },
    DesktopEntry {
        id: "enlightenment",
        name: "Enlightenment",
        category: DesktopCategory::DesktopEnvironment,
        packages: &[
            "enlightenment",
            "terminology",
            "lightdm",
            "lightdm-gtk-greeter",
            "xorg-server",
        ],
        display_manager: Some("lightdm"),
        approx_mb: 410,
    },
    DesktopEntry {
        id: "deepin",
        name: "Deepin",
        category: DesktopCategory::DesktopEnvironment,
        packages: &["deepin", "deepin-terminal", "lightdm"],
        display_manager: Some("lightdm"),
        approx_mb: 1650,
    },
    DesktopEntry {
        id: "ukui",
        name: "UKUI",
        category: DesktopCategory::DesktopEnvironment,
        packages: &["ukui", "lightdm", "lightdm-gtk-greeter", "xorg-server"],
        display_manager: Some("lightdm"),
        approx_mb: 1120,
    },
    DesktopEntry {
        id: "i3",
        name: "i3-wm",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "i3-wm",
            "i3status",
            "i3lock",
            "dmenu",
            "xorg-server",
            "xorg-xinit",
            "alacritty",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 240,
    },
    DesktopEntry {
        id: "bspwm",
        name: "bspwm",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "bspwm",
            "sxhkd",
            "polybar",
            "rofi",
            "xorg-server",
            "xorg-xinit",
            "alacritty",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 250,
    },
    DesktopEntry {
        id: "awesome",
        name: "AwesomeWM",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "awesome",
            "xorg-server",
            "xorg-xinit",
            "alacritty",
            "rofi",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 260,
    },
    DesktopEntry {
        id: "qtile",
        name: "Qtile",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "qtile",
            "xorg-server",
            "xorg-xinit",
            "alacritty",
            "rofi",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 290,
    },
    DesktopEntry {
        id: "xmonad",
        name: "XMonad",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "xmonad",
            "xmonad-contrib",
            "dmenu",
            "xorg-server",
            "xorg-xinit",
            "alacritty",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 390,
    },
    DesktopEntry {
        id: "herbstluftwm",
        name: "herbstluftwm",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "herbstluftwm",
            "polybar",
            "dmenu",
            "xorg-server",
            "xorg-xinit",
            "alacritty",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 230,
    },
    DesktopEntry {
        id: "openbox",
        name: "Openbox",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "openbox",
            "obconf-qt",
            "thunar",
            "rofi",
            "xorg-server",
            "xorg-xinit",
            "alacritty",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 250,
    },
    DesktopEntry {
        id: "fluxbox",
        name: "Fluxbox",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "fluxbox",
            "xorg-server",
            "xorg-xinit",
            "xterm",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 170,
    },
    DesktopEntry {
        id: "icewm",
        name: "IceWM",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "icewm",
            "xorg-server",
            "xorg-xinit",
            "xterm",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 165,
    },
    DesktopEntry {
        id: "jwm",
        name: "JWM",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "jwm",
            "xorg-server",
            "xorg-xinit",
            "xterm",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 140,
    },
    DesktopEntry {
        id: "fvwm3",
        name: "FVWM3",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "fvwm3",
            "xorg-server",
            "xorg-xinit",
            "xterm",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 185,
    },
    DesktopEntry {
        id: "pekwm",
        name: "pekwm",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "pekwm",
            "xorg-server",
            "xorg-xinit",
            "xterm",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 160,
    },
    DesktopEntry {
        id: "windowmaker",
        name: "Window Maker",
        category: DesktopCategory::X11WindowManager,
        packages: &[
            "windowmaker",
            "xorg-server",
            "xorg-xinit",
            "xterm",
            "ly",
        ],
        display_manager: Some("ly"),
        approx_mb: 195,
    },
];

pub fn resolve_desktop_selection(ids: &[String]) -> (Vec<&'static str>, Option<&'static str>, Option<&'static str>) {
    let mut pkgs: Vec<&'static str> = Vec::new();
    let mut chosen_dm: Option<&'static str> = None;
    let mut greetd_cmd: Option<&'static str> = None;
    let dm_priority = ["sddm", "gdm", "cosmic-greeter", "lightdm", "greetd", "ly"];
    let mut candidate_dms: Vec<&'static str> = Vec::new();
    for id in ids {
        let d = find_desktop(id);
        for &p in d.packages {
            if !pkgs.contains(&p) {
                pkgs.push(p);
            }
        }
        if let Some(dm) = d.display_manager
            && !candidate_dms.contains(&dm)
        {
            candidate_dms.push(dm);
        }
        if matches!(
            d.category,
            DesktopCategory::DesktopEnvironment | DesktopCategory::X11WindowManager
        ) {
            for tool in ["maim", "xclip"] {
                if !pkgs.contains(&tool) {
                    pkgs.push(tool);
                }
            }
        }
        if greetd_cmd.is_none() {
            greetd_cmd = match d.id {
                "hyprland" => Some("Hyprland"),
                "niri" => Some("niri-session"),
                "sway" => Some("sway"),
                "river" => Some("river"),
                "labwc" => Some("labwc"),
                "wayfire" => Some("wayfire"),
                "cage" => Some("cage foot"),
                "weston" => Some("weston"),
                _ => None,
            };
        }
    }
    for dm in dm_priority {
        if candidate_dms.contains(&dm) {
            chosen_dm = Some(dm);
            break;
        }
    }
    (pkgs, chosen_dm, greetd_cmd)
}

pub fn find_desktop(id: &str) -> &'static DesktopEntry {
    DESKTOPS
        .iter()
        .find(|d| d.id == id)
        .unwrap_or(&DESKTOPS[0])
}

pub fn resolve_gpu_packages(
    choice: GpuChoice,
    kernel: KernelChoice,
    include_lts: bool,
) -> Vec<&'static str> {
    let uses_nvidia_open = matches!(
        choice,
        GpuChoice::NvidiaOpen | GpuChoice::HybridIntelNvidia | GpuChoice::HybridAmdNvidia
    );
    if !include_lts || kernel == KernelChoice::LinuxLts || !uses_nvidia_open {
        return gpu_packages(choice, kernel);
    }
    let mut pkgs = Vec::new();
    match choice {
        GpuChoice::HybridIntelNvidia => {
            pkgs.extend(["mesa", "vulkan-intel", "intel-media-driver"]);
        }
        GpuChoice::HybridAmdNvidia => {
            pkgs.extend(["mesa", "vulkan-radeon", "xf86-video-amdgpu"]);
        }
        _ => {}
    }
    pkgs.push(kernel.headers_package());
    pkgs.push(KernelChoice::LinuxLts.headers_package());
    pkgs.extend([
        "nvidia-open-dkms",
        "nvidia-utils",
        "nvidia-settings",
        "libva-nvidia-driver",
    ]);
    if choice == GpuChoice::NvidiaOpen {
        pkgs.push("mesa");
    }
    pkgs
}

pub fn gpu_packages(choice: GpuChoice, kernel: KernelChoice) -> Vec<&'static str> {
    let nvidia_pkg = match kernel {
        KernelChoice::Linux => "nvidia-open",
        KernelChoice::LinuxLts => "nvidia-open-lts",
        KernelChoice::LinuxZen => "nvidia-open-dkms",
        KernelChoice::LinuxCachyos => "linux-cachyos-nvidia-open",
    };
    let mut pkgs = Vec::new();
    match choice {
        GpuChoice::Amd => {
            pkgs.extend(["mesa", "vulkan-radeon", "xf86-video-amdgpu"]);
        }
        GpuChoice::IntelModern => {
            pkgs.extend(["mesa", "vulkan-intel", "intel-media-driver"]);
        }
        GpuChoice::IntelLegacy => {
            pkgs.extend(["mesa", "vulkan-intel", "libva-intel-driver"]);
        }
        GpuChoice::NvidiaOpen => {
            if kernel == KernelChoice::LinuxZen {
                pkgs.push(kernel.headers_package());
            }
            pkgs.extend([
                nvidia_pkg,
                "nvidia-utils",
                "nvidia-settings",
                "libva-nvidia-driver",
                "mesa",
            ]);
        }
        GpuChoice::NvidiaNouveau => {
            pkgs.extend(["mesa", "vulkan-nouveau", "xf86-video-nouveau"]);
        }
        GpuChoice::HybridIntelNvidia => {
            if kernel == KernelChoice::LinuxZen {
                pkgs.push(kernel.headers_package());
            }
            pkgs.extend([
                "mesa",
                "vulkan-intel",
                "intel-media-driver",
                nvidia_pkg,
                "nvidia-utils",
                "nvidia-settings",
                "libva-nvidia-driver",
            ]);
        }
        GpuChoice::HybridAmdNvidia => {
            if kernel == KernelChoice::LinuxZen {
                pkgs.push(kernel.headers_package());
            }
            pkgs.extend([
                "mesa",
                "vulkan-radeon",
                "xf86-video-amdgpu",
                nvidia_pkg,
                "nvidia-utils",
                "nvidia-settings",
                "libva-nvidia-driver",
            ]);
        }
        GpuChoice::QemuVirtio => {
            pkgs.extend(["mesa", "vulkan-swrast", "qemu-guest-agent", "spice-vdagent"]);
        }
        GpuChoice::VmwareSvga => {
            pkgs.extend(["mesa", "vulkan-swrast", "open-vm-tools"]);
        }
        GpuChoice::VirtualBox => {
            pkgs.extend(["mesa", "vulkan-swrast", "virtualbox-guest-utils"]);
        }
        GpuChoice::Basic => {
            pkgs.extend(["mesa", "vulkan-swrast"]);
        }
    }
    pkgs
}

pub fn gaming_packages(choice: GpuChoice, kernel: KernelChoice) -> Vec<&'static str> {
    let mut pkgs = vec![
        "gamemode",
        "lib32-gamemode",
        "mangohud",
        "lib32-mangohud",
        "lib32-mesa",
        "lib32-vulkan-icd-loader",
    ];
    match choice {
        GpuChoice::NvidiaOpen | GpuChoice::HybridIntelNvidia | GpuChoice::HybridAmdNvidia => {
            pkgs.push("lib32-nvidia-utils");
        }
        GpuChoice::Amd => {
            pkgs.push("lib32-vulkan-radeon");
        }
        GpuChoice::IntelModern | GpuChoice::IntelLegacy => {
            pkgs.push("lib32-vulkan-intel");
        }
        _ => {}
    }
    if kernel == KernelChoice::LinuxCachyos {
        pkgs.push("scx-scheds");
    }
    pkgs
}

pub fn base_packages(
    kernel: KernelChoice,
    cpu_vendor: &str,
    enable_snapper: bool,
    has_gui: bool,
    network: NetworkStack,
) -> Vec<&'static str> {
    let mut pkgs = vec![
        "base",
        kernel.package(),
        "linux-firmware",
        "btrfs-progs",
        "dosfstools",
        "limine",
        "efibootmgr",
        "pipewire",
        "pipewire-alsa",
        "pipewire-pulse",
        "pipewire-jack",
        "wireplumber",
        "sof-firmware",
        "alsa-utils",
        "zram-generator",
        "earlyoom",
        "nftables",
        "pacman-contrib",
        "fastfetch",
        "sudo",
        "nano",
        "curl",
        "git",
    ];
    match network {
        NetworkStack::NetworkManager => pkgs.push("networkmanager"),
        NetworkStack::SystemdNetworkdIwd => pkgs.push("iwd"),
    }
    if cpu_vendor == "intel" {
        pkgs.push("intel-ucode");
    } else if cpu_vendor == "amd" {
        pkgs.push("amd-ucode");
    }
    if enable_snapper {
        pkgs.extend(["snapper", "snap-pac"]);
    }
    if kernel == KernelChoice::LinuxCachyos {
        pkgs.extend([
            "cachyos-keyring",
            "cachyos-mirrorlist",
            "ananicy-cpp",
            "cachyos-ananicy-rules",
        ]);
    }
    if has_gui {
        pkgs.extend([
            "xdg-desktop-portal",
            "pavucontrol",
            "libnotify",
            "grim",
            "slurp",
            "wl-clipboard",
            "wqy-microhei",
            "ttf-dejavu",
            "noto-fonts",
            "ttf-jetbrains-mono-nerd",
        ]);
    }
    pkgs
}
