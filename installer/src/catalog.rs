use crate::model::{DesktopCategory, DesktopEntry, GpuChoice, KernelChoice};

pub const DESKTOPS: &[DesktopEntry] = &[
    DesktopEntry {
        id: "minimal-tty",
        name: "Minimal TTY",
        category: DesktopCategory::Minimal,
        packages: &[],
        display_manager: None,
        summary: "Pure console KyokaiLinux. Zero GUI bloat, maximum control.",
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
        summary: "Dynamic tiling Wayland compositor with smooth animations.",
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
        summary: "Scrollable-tiling Wayland compositor designed for focus.",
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
        summary: "Battle-tested i3-compatible tiling Wayland compositor.",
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
        summary: "Dynamic tiling Wayland compositor configured via shell.",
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
        summary: "Lightweight stacking Wayland compositor inspired by Openbox.",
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
        summary: "3D modular Wayland compositor with classic effects.",
        approx_mb: 310,
    },
    DesktopEntry {
        id: "cage",
        name: "Cage (Kiosk)",
        category: DesktopCategory::WaylandCompositor,
        packages: &["cage", "foot", "greetd", "greetd-tuigreet"],
        display_manager: Some("greetd"),
        summary: "Minimal single-window Wayland kiosk compositor.",
        approx_mb: 160,
    },
    DesktopEntry {
        id: "weston",
        name: "Weston",
        category: DesktopCategory::WaylandCompositor,
        packages: &["weston", "foot", "greetd", "greetd-tuigreet"],
        display_manager: Some("greetd"),
        summary: "Reference Wayland compositor built for minimalism.",
        approx_mb: 190,
    },
    DesktopEntry {
        id: "plasma",
        name: "KDE Plasma",
        category: DesktopCategory::DesktopEnvironment,
        packages: &["plasma-meta", "konsole", "dolphin", "sddm"],
        display_manager: Some("sddm"),
        summary: "Modern full-featured desktop environment with Wayland default.",
        approx_mb: 1450,
    },
    DesktopEntry {
        id: "gnome",
        name: "GNOME",
        category: DesktopCategory::DesktopEnvironment,
        packages: &["gnome", "gdm", "gnome-terminal"],
        display_manager: Some("gdm"),
        summary: "Clean opinionated desktop built around workspaces.",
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
        summary: "Rust-built desktop environment with native tiling.",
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
        summary: "Classic lightweight modular X11 desktop built to last.",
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
        summary: "Traditional desktop layout with familiar Windows-like workflow.",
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
        summary: "Lightweight traditional desktop continuation of GNOME 2.",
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
        summary: "Sleek minimalist desktop featuring the Raven sidebar.",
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
        summary: "Featherweight Qt desktop ideal for older or lean systems.",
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
        summary: "Ultra-light GTK desktop with minimal RAM usage.",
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
        summary: "Distinctive fast compositor-driven desktop shell.",
        approx_mb: 410,
    },
    DesktopEntry {
        id: "deepin",
        name: "Deepin",
        category: DesktopCategory::DesktopEnvironment,
        packages: &["deepin", "deepin-terminal", "lightdm"],
        display_manager: Some("lightdm"),
        summary: "Polished visual desktop with dock and unified styling.",
        approx_mb: 1650,
    },
    DesktopEntry {
        id: "ukui",
        name: "UKUI",
        category: DesktopCategory::DesktopEnvironment,
        packages: &["ukui", "lightdm", "lightdm-gtk-greeter", "xorg-server"],
        display_manager: Some("lightdm"),
        summary: "Clean desktop layout geared toward Windows migrants.",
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
        summary: "Minimalist manual tiling window manager for X11.",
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
        summary: "Binary space partitioning tiling WM controlled by scripts.",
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
        summary: "Extensible Lua-scripted X11 tiling window manager.",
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
        summary: "Hackable tiling WM written and configured in Python.",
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
        summary: "Rock-solid minimalist tiling WM written in Haskell.",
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
        summary: "Manual IPC-controlled tiling window manager for X11.",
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
        summary: "Timeless minimalist stacking X11 window manager.",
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
        summary: "Tiny fast stacking WM with built-in tabs and panel.",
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
        summary: "Extremely frugal classic desktop bar and window manager.",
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
        summary: "Ultra-compact C window manager with zero overhead.",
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
        summary: "Virtual window manager built for deep customization.",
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
        summary: "Light tab-capable stacking WM with crisp keyboard rules.",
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
        summary: "NeXTSTEP-inspired X11 window manager with dock apps.",
        approx_mb: 195,
    },
];

pub fn find_desktop(id: &str) -> &'static DesktopEntry {
    DESKTOPS
        .iter()
        .find(|d| d.id == id)
        .unwrap_or(&DESKTOPS[0])
}

pub fn gpu_packages(choice: GpuChoice, kernel: KernelChoice) -> Vec<&'static str> {
    let nvidia_pkg = match kernel {
        KernelChoice::Linux => "nvidia-open",
        KernelChoice::LinuxLts => "nvidia-open-lts",
        KernelChoice::LinuxZen => "nvidia-open-dkms",
    };
    let mut pkgs = Vec::new();
    match choice {
        GpuChoice::Amd => {
            pkgs.extend(["mesa", "vulkan-radeon", "xf86-video-amdgpu", "libva-mesa-driver"]);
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

pub fn base_packages(kernel: KernelChoice, cpu_vendor: &str, enable_snapper: bool, has_gui: bool) -> Vec<&'static str> {
    let mut pkgs = vec![
        "base",
        kernel.package(),
        "linux-firmware",
        "btrfs-progs",
        "dosfstools",
        "limine",
        "efibootmgr",
        "networkmanager",
        "pipewire",
        "pipewire-alsa",
        "pipewire-pulse",
        "pipewire-jack",
        "wireplumber",
        "sof-firmware",
        "alsa-utils",
        "zram-generator",
        "earlyoom",
        "irqbalance",
        "ananicy-cpp",
        "pacman-contrib",
        "wqy-microhei",
        "fastfetch",
        "sudo",
        "nano",
        "curl",
        "git",
    ];
    if cpu_vendor == "intel" {
        pkgs.push("intel-ucode");
    } else if cpu_vendor == "amd" {
        pkgs.push("amd-ucode");
    }
    if enable_snapper {
        pkgs.extend(["snapper", "snap-pac"]);
    }
    if has_gui {
        pkgs.extend([
            "xdg-desktop-portal",
            "pavucontrol",
            "libnotify",
            "ttf-dejavu",
            "noto-fonts",
            "ttf-jetbrains-mono-nerd",
        ]);
    }
    pkgs
}
