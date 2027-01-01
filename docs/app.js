const HANDBOOK = {
  en: {
    navLabel: "Contents",
    meta: "v1.1.2 · x86_64 · ~678 MiB ISO · Btrfs zstd:3 · Limine",
    lead: "Minimalist Arch Linux fork built around low RAM usage, clean defaults, safe Windows dual-boot, and a strict black-and-white console installer. Zero visual bloat.",
    ctaDownload: "Download v1.1.2 ISO",
    ctaGithub: "GitHub",
    ctaScreens: "Screenshots",
    ctaTelegram: "Telegram",
    themeLight: "Light",
    themeDark: "Dark",
    copy: "Copy",
    copied: "Copied",
    sections: [
      {
        id: "overview",
        title: "Overview",
        paragraphs: [
          "KyokaiLinux is an Arch Linux base trimmed down to practical defaults. The hybrid BIOS/UEFI Limine live ISO is ~678 MiB compressed with zstd level 22 SquashFS and split firmware packages.",
          "Installed systems use en_US.UTF-8 with wqy-microhei included so desktop terminals render CJK glyphs cleanly. A new 3-size responsive Braille fastfetch logo (small, medium, large) switches automatically based on terminal dimensions."
        ],
        bullets: [
          "1024 MiB EFI System Partition (ESP_SIZE_MIB = 1024) so two kernels, initramfs, and fallback images fit comfortably.",
          "Btrfs subvolumes: @, @home, @log, @pkg, and optional @snapshots with noatime,compress=zstd:3,space_cache=v2.",
          "Monochrome Limine bootloader with 2-second timeout, Snapper entries via btrfs-ro-overlay, and an in-RAM rescue shell (break=premount).",
          "Pacman hook 96-kyokai-os-release.hook restores KyokaiLinux branding in /usr/lib/os-release after filesystem upgrades."
        ]
      },
      {
        id: "installer",
        title: "Step-by-step installer",
        bullets: [
          "Centered black-and-white dialog (kyokai install) with one question per screen in 5 languages (EN, RU, JA, ES, ZH).",
          "Disk modes: Install alongside Windows, Use free space, Use partition, Erase entire disk, or cfdisk. Windows NTFS, Recovery, and ESP remain untouched; partition tables roll back on cancel or error.",
          "Kernels: linux, linux-zen, linux-lts, or linux-cachyos, with optional backup linux-lts safety net.",
          "Two-step GPU picker: choose hardware vendor first (AMD, Intel, NVIDIA, Hybrid Intel+NVIDIA, Hybrid AMD+NVIDIA, VM, Basic), then choose only matching drivers with short explanations.",
          "Multi-select environments: 34 DEs/WMs (Space toggles, Enter continues). Only one display manager is enabled to avoid systemd conflicts.",
          "Two-step continent → city timezone picker (or UTC), NetworkManager vs systemd-networkd + iwd, optional Gaming preset ([multilib] + gamemode + mangohud + lib32), and real 2 MiB download speed mirror ranking."
        ]
      },
      {
        id: "gpu-guide",
        title: "GPU driver guide",
        paragraphs: [
          "The installer asks for your GPU vendor first and then displays only the relevant drivers. When a backup linux-lts kernel is enabled together with NVIDIA Open (or Hybrid), KyokaiLinux installs a single nvidia-open-dkms package plus headers for both kernels instead of mixing prebuilt modules and DKMS."
        ],
        table: {
          headers: ["Option", "When to choose", "Packages"],
          rows: [
            ["AMD Radeon", "All modern and older AMD Radeon GPUs (integrated or discrete).", "mesa, vulkan-radeon, xf86-video-amdgpu"],
            ["Intel Modern", "Intel Broadwell (2015+), UHD, Iris Xe, and Arc.", "mesa, vulkan-intel, intel-media-driver"],
            ["Intel Legacy", "Older Intel Gen4–Gen7 (Sandy Bridge, Ivy Bridge, Haswell).", "mesa, vulkan-intel, libva-intel-driver"],
            ["NVIDIA Open", "RTX 20/30/40/50 and GTX 16. Single nvidia-open-dkms + dual headers when backup LTS is enabled.", "nvidia-open* / nvidia-open-dkms, nvidia-utils, nvidia-settings, libva-nvidia-driver"],
            ["NVIDIA Nouveau", "Older GTX 700/900/1000 GPUs or open-source Nouveau/NVK.", "mesa, vulkan-nouveau, xf86-video-nouveau"],
            ["Hybrid: Intel + NVIDIA", "Laptops with Intel iGPU + RTX/GTX 16 dGPU.", "Intel stack + NVIDIA Open stack (DKMS with LTS)"],
            ["Hybrid: AMD + NVIDIA", "Laptops with AMD Radeon iGPU + RTX/GTX 16 dGPU.", "AMD stack + NVIDIA Open stack (DKMS with LTS)"],
            ["VM: QEMU / VirtIO", "QEMU, KVM, virt-manager guests.", "mesa, vulkan-swrast, qemu-guest-agent, spice-vdagent"],
            ["VM: VMware", "VMware Workstation / Player guests.", "mesa, vulkan-swrast, open-vm-tools"],
            ["VM: VirtualBox", "Oracle VirtualBox guests.", "mesa, vulkan-swrast, virtualbox-guest-utils"],
            ["Basic Mesa", "Fallback software rendering / unknown hardware.", "mesa, vulkan-swrast"]
          ]
        }
      },
      {
        id: "network-security",
        title: "Firewall, MAC privacy & responsiveness",
        bullets: [
          "nftables rules (/etc/nftables.conf) start with destroy table inet filter so reloads never duplicate rules. Incoming policy is drop; lo, established/related, ICMP/ICMPv6, DHCPv6 (546), and DHCPv4 (udp sport 67 udp dport 68) are allowed.",
          "MAC policy defaults avoid breaking captive portals, static DHCP leases, ISP bindings, and Wake-on-LAN: NetworkManager uses wifi.scan-rand-mac-address=yes, wifi.cloned-mac-address=stable, ethernet.cloned-mac-address=preserve; iwd uses AddressRandomization=once; systemd.link uses MACAddressPolicy=none on wired (keeps factory/kernel MAC) and wireless (lets iwd manage randomization).",
          "kyokai-update never overwrites local edits to /etc/nftables.conf, /etc/NetworkManager/conf.d/30-kyokai-mac-rand.conf, /etc/iwd/main.conf, or /etc/default/earlyoom. Upstream changes are written as .kyokainew, and active nftables/earlyoom reload only when updated.",
          "Adaptive low-RAM drop-ins (*-lowram.conf), zram, bounded /tmp, coredumpd disabled, earlyoom, journald 128M, paccache -rk2, /boot free-space hook (< 60 MiB aborts), and idle-priority Btrfs scrub/balance timers."
        ]
      },
      {
        id: "commands",
        title: "Commands",
        table: {
          headers: ["Command", "Purpose"],
          rows: [
            ["kyokai-doctor", "Health check: kernels, /boot, OOM guard, NTP, nftables, UEFI, keyring (full -Syu advice), Btrfs errors, SMART, caches"],
            ["kyokai-status", "Btrfs mount flags, /boot free space, swap/zram, orphans, .pacnew, failed units, service states"],
            ["sudo kyokai-clean [--deep]", "Requires root; prunes cache, journal, >30d Trash/thumbnails, unused flatpaks (/usr/bin/flatpak), and orphans"],
            ["kyokai-export [file]", "Export native (-Qqen) and foreign (-Qqem) package lists"],
            ["sudo kyokai-restore <file>", "Install packages from an exported list"],
            ["sudo kyokai-rollback <num>", "Promote Snapper snapshot #num to @ (keeps up to 2 @.broken backups)"],
            ["sudo kyokai-boot-repair", "Delete duplicate Kyokai UEFI NVRAM entries, recreate entry, and rebuild limine.conf"],
            ["kyokai-news", "Fetch recent Arch Linux RSS news for manual intervention items"],
            ["sudo kyokai-mirrors", "Rank top 5 Arch mirrors by real 2 MiB download speed"],
            ["sudo kyokai-limine", "Rescan kernels, Snapper snapshots, and RAM rescue shell"],
            ["sudo kyokai-balance", "Filtered Btrfs balance only when unallocated space < 20%"],
            ["sudo kyokai-nodatacow <dir>", "Set chattr +C on a directory for VM images, DBs, or torrents"],
            ["sudo kyokai-update", "Update configs from GitHub main with backup; preserves user-managed files via .kyokainew"],
            ["kyokai-fastfetch", "Run fastfetch (prefers ~/.config/fastfetch/config.jsonc, else picks small/medium/large Braille logo)"]
          ]
        }
      },
      {
        id: "qemu",
        title: "Manual testing in QEMU",
        paragraphs: [
          "Download kyokai-linux-*-x86_64.iso from the v1.1.2 release and verify its SHA-256 checksum, then create a test disk and boot in UEFI or Legacy BIOS."
        ],
        codeBlocks: [
          {
            label: "1. Create 32 GiB virtual disk",
            code: "qemu-img create -f qcow2 kyokai-test.qcow2 32G"
          },
          {
            label: "2. Boot ISO (UEFI with OVMF)",
            code: "cp /usr/share/edk2/x64/OVMF_VARS.4m.fd /tmp/kyokai-ovmf-vars.fd\nqemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=/tmp/kyokai-ovmf-vars.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -cdrom kyokai-linux-*-x86_64.iso -boot d \\\n  -device virtio-vga-gl -display gtk,gl=on \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          },
          {
            label: "3. Boot ISO (Legacy BIOS)",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -cdrom kyokai-linux-*-x86_64.iso -boot d \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          },
          {
            label: "4. Boot installed disk (UEFI)",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=/tmp/kyokai-ovmf-vars.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          }
        ]
      },
      {
        id: "caveats",
        title: "Known caveats",
        callouts: [
          {
            title: "Snapshot kernel matching",
            body: "match_snapshot_kernel matches snapshots by kernel family (cachyos, lts, zen, arch) rather than exact version string. After a minor kernel upgrade, booting an older snapshot may drop to TTY/rescue without Wi-Fi/GPU modules until you run sudo kyokai-rollback <num>."
          },
          {
            title: "kyokai-update verification",
            body: "kyokai-update downloads raw files from GitHub main over HTTPS without signature or checksum verification. User-managed configs are protected via .kyokainew, and kyokai-core (repo/PKGBUILD) is recommended when building via pacman."
          },
          {
            title: "[kyokai] pacman repository",
            body: "GitHub Pages currently serves /docs only. The built out/repo/** package database is uploaded as a GitHub Actions artifact in build-iso.yml instead of being hosted on Pages, so kyokai-ctl repo-enable reports unavailable until hosted."
          }
        ]
      },
      {
        id: "links",
        title: "Links",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Source code, issues, and CI"],
          ["Release v1.1.2", "https://github.com/munumaJlu3m/KyokaiLinux/releases/tag/v1.1.2", "ISO image and SHA-256"],
          ["Screenshots", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU installer and Limine captures"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"]
        ]
      }
    ]
  },
  ru: {
    navLabel: "Содержание",
    meta: "v1.1.2 · x86_64 · ISO ~678 МиБ · Btrfs zstd:3 · Limine",
    lead: "Минималистичный форк Arch Linux: низкий расход RAM, строгие чёрно-белые дефолты, безопасный дуалбут с Windows и пошаговый консольный установщик без визуального мусора.",
    ctaDownload: "Скачать ISO v1.1.2",
    ctaGithub: "GitHub",
    ctaScreens: "Скриншоты",
    ctaTelegram: "Telegram",
    themeLight: "Светлая",
    themeDark: "Тёмная",
    copy: "Копировать",
    copied: "Скопировано",
    sections: [
      {
        id: "overview",
        title: "О системе",
        paragraphs: [
          "KyokaiLinux — чистый Arch Linux с практическими дефолтами. Гибридный BIOS/UEFI ISO с Limine весит ~678 МиБ (SquashFS zstd -22 и раздельные пакеты прошивок).",
          "Установленная система работает в en_US.UTF-8 со шрифтом wqy-microhei (CJK и спецсимволы отображаются без квадратов). Новый адаптивный fastfetch автоматически подбирает маленький, средний или большой Braille-логотип под размер окна терминала."
        ],
        bullets: [
          "Раздел ESP увеличен до 1024 МиБ (ESP_SIZE_MIB = 1024): два ядра, initramfs и fallback-образы спокойно помещаются в /boot.",
          "Подтома Btrfs: @, @home, @log, @pkg и опционально @snapshots с noatime,compress=zstd:3,space_cache=v2.",
          "Монохромный Limine (таймаут 2s), снэпшоты через btrfs-ro-overlay и RAM rescue shell (break=premount).",
          "Pacman-хук 96-kyokai-os-release.hook автоматически возвращает брендинг KyokaiLinux в /usr/lib/os-release после обновления пакета filesystem."
        ]
      },
      {
        id: "installer",
        title: "Пошаговый установщик",
        bullets: [
          "Чёрно-белое окно по центру (kyokai install), один вопрос на экран, 5 языков (EN, RU, JA, ES, ZH).",
          "Режимы диска: Рядом с Windows, В свободное место, На раздел, Стереть весь диск или cfdisk. Windows NTFS, Recovery и ESP не трогаются; при отмене или ошибке таблица разделов откатывается.",
          "Ядра: linux, linux-zen, linux-lts или linux-cachyos, с опцией запасного linux-lts.",
          "Выбор видеокарты в 2 шага: сначала тип/производитель (AMD, Intel, NVIDIA, гибрид Intel+NVIDIA, гибрид AMD+NVIDIA, ВМ, базовый), затем только подходящие драйверы с коротким пояснением.",
          "Выбор нескольких окружений сразу из 34 DE/WM (Пробел отмечает, Enter продолжает). Включается ровно один display manager.",
          "Часовой пояс в 2 шага (регион → город или UTC), выбор NetworkManager или systemd-networkd + iwd, игровой пресет ([multilib] + gamemode + mangohud + lib32) и рейтинг зеркал по реальной скорости 2 МиБ."
        ]
      },
      {
        id: "gpu-guide",
        title: "Какие драйверы видеокарты выбирать",
        paragraphs: [
          "Установщик сначала спрашивает, какая у вас видеокарта, и затем показывает только нужные варианты с подсказкой. Если включено запасное ядро linux-lts вместе с NVIDIA Open (или гибридом), ставится один пакет nvidia-open-dkms и заголовки обоих ядер — конфликта nvidia-open-dkms с nvidia-open-lts больше нет."
        ],
        table: {
          headers: ["Пункт", "Когда выбирать", "Пакеты"],
          rows: [
            ["AMD Radeon", "Любые видеокарты и встройки AMD Radeon.", "mesa, vulkan-radeon, xf86-video-amdgpu"],
            ["Intel Modern", "Встройки Intel от Broadwell (2015+), UHD, Iris Xe и Arc.", "mesa, vulkan-intel, intel-media-driver"],
            ["Intel Legacy", "Старые встройки Intel Gen4–Gen7 (Sandy/Ivy/Haswell).", "mesa, vulkan-intel, libva-intel-driver"],
            ["NVIDIA Open", "RTX 20/30/40/50 и GTX 16. С запасным LTS автоматически ставится один nvidia-open-dkms + headers обоих ядер.", "nvidia-open* / nvidia-open-dkms, nvidia-utils, nvidia-settings, libva-nvidia-driver"],
            ["NVIDIA Nouveau", "Старые GTX 700/900/1000 или открытый драйвер Nouveau/NVK.", "mesa, vulkan-nouveau, xf86-video-nouveau"],
            ["Hybrid: Intel + NVIDIA", "Ноутбук Intel + дискретная RTX/GTX 16.", "стек Intel + NVIDIA Open (DKMS с LTS)"],
            ["Hybrid: AMD + NVIDIA", "Ноутбук AMD Radeon + дискретная RTX/GTX 16.", "стек AMD + NVIDIA Open (DKMS с LTS)"],
            ["VM: QEMU / VirtIO", "QEMU, KVM, virt-manager.", "mesa, vulkan-swrast, qemu-guest-agent, spice-vdagent"],
            ["VM: VMware", "VMware Workstation / Player.", "mesa, vulkan-swrast, open-vm-tools"],
            ["VM: VirtualBox", "Oracle VirtualBox.", "mesa, vulkan-swrast, virtualbox-guest-utils"],
            ["Basic Mesa", "Универсальный программный рендер / неизвестная карта.", "mesa, vulkan-swrast"]
          ]
        }
      },
      {
        id: "network-security",
        title: "Файрвол, MAC и отзывчивость",
        bullets: [
          "В /etc/nftables.conf добавлен destroy table inet filter в начале — перезагрузка больше не дублирует правила. Входящие по умолчанию drop; разрешены lo, established/related, ICMP/ICMPv6, DHCPv6 (546) и DHCPv4 (udp sport 67 udp dport 68).",
          "Безопасные дефолты MAC: не ломают captive-порталы, привязку по MAC у провайдера, статический DHCP и Wake-on-LAN. NetworkManager: wifi.scan-rand-mac-address=yes, wifi.cloned-mac-address=stable, ethernet.cloned-mac-address=preserve; iwd: AddressRandomization=once; systemd.link: MACAddressPolicy=none для Ethernet (сохраняет заводской/ядерный MAC) и Wi-Fi (управляется iwd).",
          "kyokai-update не затирает пользовательские правки в /etc/nftables.conf, /etc/NetworkManager/conf.d/30-kyokai-mac-rand.conf, /etc/iwd/main.conf и /etc/default/earlyoom — новая версия сохраняется рядом как .kyokainew, а активные nftables/earlyoom перезагружаются только при изменении.",
          "Отдельные drop-in *-lowram.conf, zram, ограниченный /tmp, отключённый coredumpd, earlyoom, journald 128M, paccache -rk2, хук /boot (< 60 МиБ стоп), и idle-таймеры scrub/balance."
        ]
      },
      {
        id: "commands",
        title: "Команды",
        table: {
          headers: ["Команда", "Назначение"],
          rows: [
            ["kyokai-doctor", "Проверка здоровья: ядра, /boot, OOM, NTP, nftables, UEFI, keyring (полное -Syu), ошибки Btrfs, SMART, кэши"],
            ["kyokai-status", "Флаги Btrfs, /boot, zram, сироты, .pacnew, failed-юниты и службы"],
            ["sudo kyokai-clean [--deep]", "Требует root; чистит кэш, логи, Trash/миниатюры >30 дн., flatpak (/usr/bin/flatpak) и сироты"],
            ["kyokai-export [файл]", "Сохранить списки native (-Qqen) и foreign (-Qqem) пакетов"],
            ["sudo kyokai-restore <файл>", "Установить пакеты из списка"],
            ["sudo kyokai-rollback <num>", "Сделать снэпшот #num рабочим @ (хранит до 2 @.broken)"],
            ["sudo kyokai-boot-repair", "Удалить старые дубликаты Kyokai в UEFI NVRAM, пересоздать запись и limine.conf"],
            ["kyokai-news", "Проверить RSS новостей Arch на manual intervention"],
            ["sudo kyokai-mirrors", "Выбрать топ-5 зеркал Arch по реальной скорости 2 МиБ"],
            ["sudo kyokai-limine", "Пересканировать ядра, снэпшоты и RAM rescue shell"],
            ["sudo kyokai-balance", "Умный Btrfs balance только при unallocated < 20%"],
            ["sudo kyokai-nodatacow <dir>", "Включить chattr +C для VM-образов, БД или торрентов"],
            ["sudo kyokai-update", "Обновить конфиги с GitHub main с бэкапом; пользовательские файлы сохраняются через .kyokainew"],
            ["kyokai-fastfetch", "Запустить fastfetch (приоритет у ~/.config/fastfetch/config.jsonc, иначе small/medium/large)"]
          ]
        }
      },
      {
        id: "qemu",
        title: "Ручное тестирование в QEMU",
        paragraphs: [
          "Скачайте kyokai-linux-*-x86_64.iso из релиза v1.1.2, проверьте SHA-256, создайте виртуальный диск и запустите в режиме UEFI или Legacy BIOS."
        ],
        codeBlocks: [
          {
            label: "1. Создать диск 32 ГиБ",
            code: "qemu-img create -f qcow2 kyokai-test.qcow2 32G"
          },
          {
            label: "2. Запустить ISO (UEFI + OVMF)",
            code: "cp /usr/share/edk2/x64/OVMF_VARS.4m.fd /tmp/kyokai-ovmf-vars.fd\nqemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=/tmp/kyokai-ovmf-vars.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -cdrom kyokai-linux-*-x86_64.iso -boot d \\\n  -device virtio-vga-gl -display gtk,gl=on \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          },
          {
            label: "3. Запустить ISO (Legacy BIOS)",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -cdrom kyokai-linux-*-x86_64.iso -boot d \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          },
          {
            label: "4. Загрузить установленную систему (UEFI)",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=/tmp/kyokai-ovmf-vars.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          }
        ]
      },
      {
        id: "caveats",
        title: "Известные нюансы",
        callouts: [
          {
            title: "Подбор ядра для снэпшота",
            body: "match_snapshot_kernel сопоставляет снэпшот с ядром по семейству (cachyos, lts, zen, arch), а не по точной версии. После минорного обновления ядра старый снэпшот может загрузиться в TTY/rescue (без модулей Wi-Fi/GPU) до выполнения sudo kyokai-rollback <num>."
          },
          {
            title: "Проверка хэшей в kyokai-update",
            body: "kyokai-update качает сырые файлы с ветки main по HTTPS без проверки подписи или хэша. Локальные правки защищены через .kyokainew; для пакетной установки используйте repo/PKGBUILD (kyokai-core)."
          },
          {
            title: "Репозиторий [kyokai]",
            body: "GitHub Pages сейчас отдаёт только /docs. Собранная база out/repo/** уходит в артефакт GitHub Actions (build-iso.yml), поэтому kyokai-ctl repo-enable честно сообщает, что репозиторий пока не размещён на Pages."
          }
        ]
      },
      {
        id: "links",
        title: "Ссылки",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Исходники, баг-трекер и CI"],
          ["Релиз v1.1.2", "https://github.com/munumaJlu3m/KyokaiLinux/releases/tag/v1.1.2", "ISO и SHA-256"],
          ["Скриншоты", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "Снимки из QEMU"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"]
        ]
      }
    ]
  },
  ja: {
    navLabel: "目次",
    meta: "v1.1.2 · x86_64 · 約 678 MiB ISO · Btrfs zstd:3 · Limine",
    lead: "省メモリ・シンプルな初期設定・安全な Windows デュアルブートを備えたミニマル Arch Linux フォーク。モノクロのステップ式インストーラー。",
    ctaDownload: "ISO v1.1.2",
    ctaGithub: "GitHub",
    ctaScreens: "スクリーンショット",
    ctaTelegram: "Telegram",
    themeLight: "ライト",
    themeDark: "ダーク",
    copy: "コピー",
    copied: "コピー済",
    sections: [
      {
        id: "overview",
        title: "概要",
        paragraphs: [
          "zstd レベル 22 圧縮で約 678 MiB のライブ ISO。OS は en_US.UTF-8 ですが wqy-microhei を標準搭載しています。端末サイズに応じて small/medium/large の Braille ロゴを自動選択する fastfetch を同梱。"
        ],
        bullets: [
          "ESP を 1024 MiB に拡大 (2 カーネル + initramfs + fallback 用)。",
          "Btrfs zstd:3 + モノクロ Limine + RAM rescue shell。",
          "96-kyokai-os-release.hook で filesystem 更新後も KyokaiLinux 表記を維持。"
        ]
      },
      {
        id: "installer",
        title: "インストーラーと GPU 2 ステップ選択",
        bullets: [
          "まず GPU ベンダー (AMD / Intel / NVIDIA / ハイブリッド / VM / Basic) を選び、次に該当ドライバのみを説明付きで表示。",
          "backup linux-lts + NVIDIA Open (またはハイブリッド) 時は nvidia-open-dkms を 1 つと両カーネルの headers を導入し競合を回避。",
          "34 種類の DE/WM、2 ステップタイムゾーン、NetworkManager / iwd、速度順ミラー選択。"
        ]
      },
      {
        id: "commands",
        title: "主要コマンド",
        table: {
          headers: ["コマンド", "用途"],
          rows: [
            ["kyokai-doctor", "健全性チェック (full -Syu 推奨、Btrfs、UEFI、SMART)"],
            ["sudo kyokai-clean [--deep]", "root 必須。キャッシュ・/usr/bin/flatpak・孤立パッケージ整理"],
            ["sudo kyokai-boot-repair", "重複 Kyokai UEFI 項目を削除してから再作成"],
            ["sudo kyokai-update", "設定更新 (nftables/MAC/iwd/earlyoom は .kyokainew で保護)"],
            ["kyokai-fastfetch", "ウィンドウサイズに合わせてロゴサイズを自動切替"]
          ]
        }
      },
      {
        id: "caveats",
        title: "既知の注意点",
        callouts: [
          {
            title: "スナップショットのカーネル判定",
            body: "match_snapshot_kernel は厳密なバージョンではなく系列 (cachyos/lts/zen/arch) で一致させます。マイナー更新後の古いスナップショットはロールバックまで TTY 起動になる場合があります。"
          },
          {
            title: "kyokai-update と [kyokai] リポ",
            body: "kyokai-update は GitHub main から署名検証なしで取得します。out/repo/** は現在 GitHub Actions アーティファクトのみの出力です。"
          }
        ]
      }
    ]
  },
  es: {
    navLabel: "Contenido",
    meta: "v1.1.2 · x86_64 · ISO ~678 MiB · Btrfs zstd:3 · Limine",
    lead: "Fork minimalista de Arch Linux con poca RAM, dual-boot seguro con Windows e instalador monocromático paso a paso.",
    ctaDownload: "Descargar v1.1.2",
    ctaGithub: "GitHub",
    ctaScreens: "Capturas",
    ctaTelegram: "Telegram",
    themeLight: "Claro",
    themeDark: "Oscuro",
    copy: "Copiar",
    copied: "Copiado",
    sections: [
      {
        id: "overview",
        title: "Resumen",
        paragraphs: [
          "ISO híbrida Limine de ~678 MiB con zstd 22. Incluye fastfetch adaptable con 3 tamaños de logo Braille (small, medium, large) según el tamaño de la ventana."
        ],
        bullets: [
          "ESP ampliada a 1024 MiB para dos kernels + initramfs + fallback.",
          "destroy table inet filter en nftables y DHCP limitado a sport 67 dport 68.",
          "MAC estable por defecto (stable/preserve/once) y hook 96-kyokai-os-release.hook."
        ]
      },
      {
        id: "installer",
        title: "Instalador y selector GPU en 2 pasos",
        bullets: [
          "Primero pregunta el fabricante (AMD, Intel, NVIDIA, híbrido, VM, básico) y luego muestra solo los drivers compatibles con breve explicación.",
          "Con linux-lts de respaldo + NVIDIA Open usa un único nvidia-open-dkms y headers de ambos kernels sin conflictos.",
          "34 entornos DE/WM, zona horaria en 2 pasos, NetworkManager o systemd-networkd + iwd."
        ]
      },
      {
        id: "commands",
        title: "Comandos",
        table: {
          headers: ["Comando", "Propósito"],
          rows: [
            ["kyokai-doctor", "Revisión general (recomienda pacman -Sy archlinux-keyring && pacman -Syu)"],
            ["sudo kyokai-clean [--deep]", "Requiere root; comprueba /usr/bin/flatpak y limpia cachés"],
            ["sudo kyokai-boot-repair", "Elimina entradas duplicadas Kyokai en UEFI antes de recrear"],
            ["sudo kyokai-update", "Actualiza configs conservando cambios locales en .kyokainew"],
            ["kyokai-fastfetch", "Selecciona automáticamente el tamaño de logo Braille"]
          ]
        }
      },
      {
        id: "caveats",
        title: "Notas conocidas",
        callouts: [
          {
            title: "Coincidencia de kernel y repositorio",
            body: "match_snapshot_kernel compara por familia de kernel, no versión exacta. kyokai-update descarga de main sin firma y out/repo/** se publica solo como artefacto de CI."
          }
        ]
      }
    ]
  },
  zh: {
    navLabel: "目录",
    meta: "v1.1.2 · x86_64 · ISO 约 678 MiB · Btrfs zstd:3 · Limine",
    lead: "追求低内存占用、干净默认配置与安全 Windows 双系统的极简 Arch Linux 分支，采用纯黑白分步控制台安装器。",
    ctaDownload: "下载 v1.1.2",
    ctaGithub: "GitHub",
    ctaScreens: "截图",
    ctaTelegram: "Telegram",
    themeLight: "浅色",
    themeDark: "深色",
    copy: "复制",
    copied: "已复制",
    sections: [
      {
        id: "overview",
        title: "简介",
        paragraphs: [
          "采用 zstd 22 级压缩，混合 BIOS/UEFI ISO 约 678 MiB。内置响应式 fastfetch，根据终端窗口大小自动切换 small / medium / large 三档盲文徽标。"
        ],
        bullets: [
          "ESP 扩容至 1024 MiB，轻松容纳双内核、initramfs 与 fallback 镜像。",
          "nftables 顶部加入 destroy table inet filter 并收窄 DHCP 规则为 sport 67 dport 68。",
          "MAC 默认采用 stable / preserve / once，避免破坏校园网、静态租约与 Wake-on-LAN。"
        ]
      },
      {
        id: "installer",
        title: "两步显卡选择与冲突修复",
        bullets: [
          "先选择显卡厂商/类型（AMD、Intel、NVIDIA、双显卡、虚拟机、基础），再仅列出对应驱动与说明。",
          "同时启用备用 linux-lts 与 NVIDIA Open 时仅安装单个 nvidia-open-dkms 及双内核 headers，避免与 nvidia-open-lts 冲突。",
          "通过 96-kyokai-os-release.hook 在 filesystem 升级后保留 KyokaiLinux 标识。"
        ]
      },
      {
        id: "commands",
        title: "常用命令",
        table: {
          headers: ["命令", "用途"],
          rows: [
            ["kyokai-doctor", "系统体检（提示完整 pacman -Sy archlinux-keyring && pacman -Syu）"],
            ["sudo kyokai-clean [--deep]", "检查 root 权限并使用 /usr/bin/flatpak 清理缓存与孤立包"],
            ["sudo kyokai-boot-repair", "重建前删除重复的 Kyokai UEFI NVRAM 启动项"],
            ["sudo kyokai-update", "更新配置并通过 .kyokainew 保留本地修改"],
            ["kyokai-fastfetch", "按窗口尺寸自动选择盲文徽标大小"]
          ]
        }
      },
      {
        id: "caveats",
        title: "已知说明",
        callouts: [
          {
            title: "快照内核匹配与更新来源",
            body: "match_snapshot_kernel 按内核系列（cachyos/lts/zen/arch）匹配而非精确版本；kyokai-update 从 main 拉取且无签名校验；out/repo/** 目前仅作为 CI 构建产物上传。"
          }
        ]
      }
    ]
  }
};

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

let currentLang = localStorage.getItem("kyokai_lang") || "en";
if (!HANDBOOK[currentLang]) currentLang = "en";
let currentTheme = localStorage.getItem("kyokai_theme") || "dark";
if (currentTheme !== "light" && currentTheme !== "dark") currentTheme = "dark";

function applyTheme(theme) {
  currentTheme = theme;
  document.documentElement.dataset.theme = theme;
  localStorage.setItem("kyokai_theme", theme);
  const data = HANDBOOK[currentLang] || HANDBOOK.en;
  document.getElementById("theme-toggle").textContent =
    theme === "dark" ? data.themeLight : data.themeDark;
}

function buildCodeBlock(item, labels) {
  const box = el("div", "code-block");
  const head = el("div", "code-head");
  head.appendChild(el("span", "", item.label));
  const btn = el("button", "copy-btn", labels.copy);
  btn.type = "button";
  btn.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(item.code);
      btn.textContent = labels.copied;
      setTimeout(() => {
        btn.textContent = labels.copy;
      }, 1400);
    } catch (_err) {
      btn.textContent = labels.copy;
    }
  });
  head.appendChild(btn);
  box.appendChild(head);
  const pre = el("pre");
  pre.appendChild(el("code", "", item.code));
  box.appendChild(pre);
  return box;
}

function render(lang) {
  currentLang = HANDBOOK[lang] ? lang : "en";
  const data = HANDBOOK[currentLang];
  document.documentElement.lang = currentLang;
  localStorage.setItem("kyokai_lang", currentLang);

  document.querySelectorAll(".lang-switch button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.lang === currentLang);
  });

  document.getElementById("nav-label").textContent = data.navLabel;
  document.getElementById("hero-meta").textContent = data.meta;
  document.getElementById("hero-lead").textContent = data.lead;
  document.getElementById("cta-download").textContent = data.ctaDownload;
  document.getElementById("cta-github").textContent = data.ctaGithub;
  document.getElementById("cta-screens").textContent = data.ctaScreens;
  document.getElementById("cta-telegram").textContent = data.ctaTelegram;
  document.getElementById("theme-toggle").textContent =
    currentTheme === "dark" ? data.themeLight : data.themeDark;

  const toc = document.getElementById("toc");
  const container = document.getElementById("sections");
  toc.innerHTML = "";
  container.innerHTML = "";

  data.sections.forEach((sec, idx) => {
    const link = el("a", idx === 0 ? "active" : "", sec.title);
    link.href = "#" + sec.id;
    link.addEventListener("click", () => {
      toc.querySelectorAll("a").forEach((a) => a.classList.remove("active"));
      link.classList.add("active");
    });
    toc.appendChild(link);

    const section = el("section", "doc-section");
    section.id = sec.id;
    section.appendChild(el("h2", "", sec.title));

    if (sec.paragraphs) {
      sec.paragraphs.forEach((p) => section.appendChild(el("p", "", p)));
    }
    if (sec.bullets) {
      const ul = el("ul");
      sec.bullets.forEach((b) => ul.appendChild(el("li", "", b)));
      section.appendChild(ul);
    }
    if (sec.table) {
      const wrap = el("div", "table-wrap");
      const table = el("table", "doc-table");
      const thead = el("thead");
      const hr = el("tr");
      sec.table.headers.forEach((h) => hr.appendChild(el("th", "", h)));
      thead.appendChild(hr);
      table.appendChild(thead);
      const tbody = el("tbody");
      sec.table.rows.forEach((cols) => {
        const tr = el("tr");
        cols.forEach((val, colIdx) => {
          const td = el("td");
          if (colIdx === 0) {
            td.appendChild(el("code", "", val));
          } else {
            td.textContent = val;
          }
          tr.appendChild(td);
        });
        tbody.appendChild(tr);
      });
      table.appendChild(tbody);
      wrap.appendChild(table);
      section.appendChild(wrap);
    }
    if (sec.codeBlocks) {
      sec.codeBlocks.forEach((item) => section.appendChild(buildCodeBlock(item, data)));
    }
    if (sec.callouts) {
      sec.callouts.forEach((c) => {
        const box = el("div", "callout");
        box.appendChild(el("div", "callout-title", c.title));
        box.appendChild(el("p", "", c.body));
        section.appendChild(box);
      });
    }
    if (sec.links) {
      const grid = el("div", "link-grid");
      sec.links.forEach(([name, href, sub]) => {
        const a = el("a", "link-card");
        a.href = href;
        a.target = "_blank";
        a.rel = "noopener";
        a.appendChild(el("strong", "", name));
        a.appendChild(el("span", "", sub));
        grid.appendChild(a);
      });
      section.appendChild(grid);
    }
    container.appendChild(section);
  });
}

document.querySelectorAll(".lang-switch button").forEach((btn) => {
  btn.addEventListener("click", () => render(btn.dataset.lang));
});

document.getElementById("theme-toggle").addEventListener("click", () => {
  applyTheme(currentTheme === "dark" ? "light" : "dark");
});

applyTheme(currentTheme);
render(currentLang);
