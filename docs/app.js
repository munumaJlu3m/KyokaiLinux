const DOCS = {
  ru: {
    navLabel: "Разделы",
    title: "KyokaiLinux",
    lead: "Минималистичная сборка на базе Arch Linux с Btrfs (zstd:3), Limine и чистым консольным установщиком.",
    meta: "Версия 1.1.5 · x86_64 · ISO ~678 МиБ · BIOS и UEFI",
    copy: "Копировать",
    copied: "Скопировано",
    sections: [
      {
        id: "about",
        title: "Что внутри",
        paragraphs: [
          "Это Arch Linux без лишних обёрток. На диске создаются подтома Btrfs @, @home, @log, @pkg и (по желанию) @snapshots со сжатием zstd:3. Раздел ESP занимает 1024 МиБ, чтобы спокойно помещались два ядра и initramfs.",
          "Локаль и раскладка (для RU — us,ru по Alt+Shift) подставляются по языку установщика; шрифт wqy-microhei ставится только для JA/ZH. Прошивки linux-firmware делятся по производителю видеокарты, а зеркала ранжируются по реальному HTTP-пингу (мс)."
        ],
        bullets: [
          "Загрузчик Limine (таймаут 2 сек) с пунктами для снэпшотов и аварийной консолью в RAM (break=premount).",
          "Ядра на выбор: linux, linux-zen, linux-lts или linux-cachyos, плюс опциональное запасное linux-lts.",
          "Изолированная установка сразу нескольких окружений из 34 вариантов (DE и WM) в детерминированном порядке. Для Hyprland/labwc/sway/niri/i3 ставятся лёгкие утилиты, а при выборе только KDE Plasma KWallet не отключается.",
          "Общие куки и логины браузеров между окружениями через gnome-keyring (если выбрано больше одного окружения или WM без KDE).",
          "Пресет «Игры» ставит подходящие lib32-драйверы (включая lib32-vulkan-swrast в ВМ и lib32-vulkan-nouveau), игровые утилиты и сразу Steam.",
          "Адаптивный белый fastfetch (small, medium, large) с жирным hostname@username и OS Age без :: и разделителей. Работает через .bashrc; ~/.config/fastfetch/config.jsonc имеет приоритет.",
          "Хук 96-kyokai-os-release.hook восстанавливает /usr/lib/os-release после обновлений пакета filesystem."
        ]
      },
      {
        id: "desktops",
        title: "Окружения и горячие клавиши",
        paragraphs: [
          "Hyprland (0.57+, hyprland.lua) и labwc сразу настроены в тёмном монохромном стиле: сверху кнопка Apps (fuzzel), рабочие столы 1 2 3, часы, CPU и RAM (использовано/всего, %), без IP-адреса и VOL. Для GTK3/GTK4 включён Adwaita-dark и единый gtk.css, поэтому pcmanfm сразу тёмный."
        ],
        table: {
          headers: ["Сочетание", "labwc", "Hyprland"],
          rows: [
            ["Win + Enter", "Терминал", "Терминал"],
            ["Win + B", "Браузер (kyokai-browser)", "Браузер (kyokai-browser)"],
            ["Win + F", "Поиск приложений (fuzzel)", "Поиск приложений (fuzzel)"],
            ["Win + E", "Файловый менеджер (pcmanfm)", "Файловый менеджер"],
            ["Win + Q", "Закрыть окно", "Закрыть окно"],
            ["Win + M", "Развернуть окно", "Развернуть окно"],
            ["Win + Shift + F", "Полный экран", "Полный экран"],
            ["Print / Shift+Print", "Скриншот в буфер обмена", "Скриншот в буфер обмена"]
          ]
        },
        note: {
          title: "Контекстное меню labwc",
          body: "По правому клику на рабочем столе доступны только Terminal, Reconfigure и Exit."
        }
      },
      {
        id: "network",
        title: "Сеть: NetworkManager или networkd + iwd",
        paragraphs: [
          "Оба варианта поддерживают кабель и Wi-Fi. Разница в удобстве управления и расходе памяти."
        ],
        table: {
          headers: ["Вариант", "Как работает", "Когда брать"],
          rows: [
            ["NetworkManager", "Служба с апплетом в трее, nmtui и nmcli. Удобные профили, VPN (WireGuard/OpenVPN), прокси и модемы.", "Для большинства ПК и ноутбуков (~20–30 МБ RAM)."],
            ["systemd-networkd + iwd", "DHCP и линки ведёт systemd-networkd, Wi-Fi — лёгкий iwd (iwctl). Минимум фоновых демонов.", "Когда важен минимальный расход RAM и текстовые конфиги."]
          ]
        },
        note: {
          title: "MAC-адреса",
          body: "В NetworkManager для Wi-Fi включены wifi.scan-rand-mac-address=yes и wifi.cloned-mac-address=stable, для Ethernet — preserve. В iwd стоит AddressRandomization=once. Файлы .link ставят MACAddressPolicy=none, сохраняя заводской MAC для провайдера и Wake-on-LAN."
        }
      },
      {
        id: "gpu",
        title: "Видеодрайверы",
        paragraphs: [
          "Установщик сначала спрашивает производителя видеокарты, потом предлагает подходящие драйверы. При выборе запасного linux-lts с NVIDIA Open или гибридом ставится один nvidia-open-dkms и headers для обоих ядер без конфликтов."
        ],
        table: {
          headers: ["Пункт", "Для каких карт", "Что ставится"],
          rows: [
            ["AMD Radeon", "Все карты и встройки AMD.", "mesa, vulkan-radeon, xf86-video-amdgpu"],
            ["Intel Modern", "Intel Broadwell (2015+), UHD, Iris Xe, Arc.", "mesa, vulkan-intel, intel-media-driver"],
            ["Intel Legacy", "Старые Intel Core 2–4 поколения.", "mesa, vulkan-intel, libva-intel-driver"],
            ["NVIDIA Open", "RTX 20/30/40/50 и GTX 16.", "nvidia-open* / nvidia-open-dkms, nvidia-utils, nvidia-settings, libva-nvidia-driver"],
            ["NVIDIA Nouveau", "Старые GTX 700/900/1000 или открытый драйвер.", "mesa, vulkan-nouveau, xf86-video-nouveau"],
            ["Intel/AMD + NVIDIA", "Ноутбуки с гибридной графикой.", "Встройка + NVIDIA Open (DKMS при LTS)"],
            ["QEMU / VMware / VirtualBox", "Виртуальные машины.", "mesa, vulkan-swrast + guest tools"]
          ]
        }
      },
      {
        id: "storage",
        title: "Локальное хранилище kyokai-storage",
        paragraphs: [
          "Встроенное веб-хранилище для домашней сети. Файлы лежат в /srv/kyokai-storage (симлинк ~/Storage), интерфейс работает на порту 8090 и открыт в nftables только для частных подсетей (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16). Доступ защищён токеном (kyokai-storage token, HttpOnly cookie и CSRF-проверкой Origin)."
        ],
        bullets: [
          "При первом запуске на пустом каталоге создаются папки Photos, Videos, Notes и Docs. Внутри папок доступны вкладки фильтрации по категориям.",
          "Фото и видео отображаются в masonry-галерее без рамок и подписей. Дата, размер, скачивание, переименование, перенос и удаление открываются по клику.",
          "Вставка из буфера обмена (Ctrl+V): изображения, файлы и обычный текст сразу загружаются в текущую папку.",
          "Текстовые файлы редактируются прямо в браузере (Ctrl+S), видео поддерживает перемотку (HTTP Range), скачивание защищено sandbox CSP (SVG/HTML отдаются как вложения)."
        ],
        codeBlocks: [
          {
            label: "Перенос хранилища на другой ПК",
            code: "kyokai-storage pack\nsudo kyokai-storage unpack kyokai-storage-YYYYMMDD.tar.zst"
          }
        ]
      },
      {
        id: "commands",
        title: "Команды",
        table: {
          headers: ["Команда", "Что делает"],
          rows: [
            ["kyokai-storage [status|token]", "Статус хранилища, LAN URL с ?token= или вывод токена доступа."],
            ["kyokai-storage pack [file.tar.zst]", "Упаковать хранилище в один архив tar.zst (вне папки хранилища)."],
            ["sudo kyokai-storage unpack <file>", "Проверить и распаковать архив в хранилище на другом ПК."],
            ["sudo kyokai-storage enable|disable", "Включить или выключить сервис и правило nftables (:8090)."],
            ["kyokai-screenshot [region]", "Скриншот экрана или области в буфер обмена."],
            ["kyokai-doctor", "Проверка ядер, /boot, OOM, NTP, nftables, UEFI, keyring, Btrfs и SMART."],
            ["kyokai-status", "Монтирование Btrfs, место на /boot, zram, сироты, .pacnew и службы."],
            ["sudo kyokai-clean [--deep]", "Чистка кэша, логов, старой корзины/миниатюр, flatpak и сирот."],
            ["sudo kyokai-rollback <num>", "Откат на снэпшот Snapper (старый @ сохраняется как @.broken)."],
            ["sudo kyokai-boot-repair", "Очистка дубликатов UEFI, создание записи и пересборка limine.conf."],
            ["sudo kyokai-mirrors", "Проверка пинга зеркал Arch (мс) и выбор топ-5."],
            ["sudo kyokai-update [--check]", "Обновление kyokai-ctl и конфигов из GitHub Releases с проверкой SHA-256 (локальные правки сохраняются, новые пишутся в .kyokainew)."],
            ["kyokai-fastfetch", "Запуск fastfetch (пользовательский конфиг или адаптивный логотип)."]
          ]
        }
      },
      {
        id: "qemu",
        title: "Запуск в QEMU",
        codeBlocks: [
          {
            label: "Создать диск и NVRAM",
            code: "qemu-img create -f qcow2 kyokai-test.qcow2 32G\ncp /usr/share/edk2/x64/OVMF_VARS.4m.fd ./OVMF_VARS.fd"
          },
          {
            label: "Загрузить установщик (UEFI)",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=./OVMF_VARS.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -cdrom out/kyokai-linux-*-x86_64.iso -boot d \\\n  -device virtio-vga-gl -display gtk,gl=on \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          },
          {
            label: "Загрузить установленную систему",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=./OVMF_VARS.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -device virtio-vga-gl -display gtk,gl=on \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          }
        ]
      },
      {
        id: "limits",
        title: "Ограничения",
        bullets: [
          "match_snapshot_kernel подбирает ядро для снэпшота по семейству (cachyos, lts, zen, arch), а не по точной версии. При откате kyokai-rollback предупреждает, если /boot и модули снэпшота расходятся.",
          "В nftables цепочка forward имеет policy drop с правилом ct state { established, related } accept — для Docker, Podman, libvirt, Waydroid, SSH, mDNS и KDE Connect добавляйте явные правила в /etc/nftables.conf.",
          "kyokai-update проверяет SHA-256 по манифесту из GitHub Releases (HTTPS, пока без GPG-подписи) и сохраняет локально изменённые файлы.",
          "Репозиторий [kyokai] (out/repo/**) пока публикуется только как артефакт GitHub Actions."
        ]
      }
    ]
  },
  en: {
    navLabel: "Sections",
    title: "KyokaiLinux",
    lead: "Minimal Arch Linux setup with Btrfs (zstd:3), Limine, and a clean console installer.",
    meta: "Version 1.1.5 · x86_64 · ISO ~678 MiB · BIOS and UEFI",
    copy: "Copy",
    copied: "Copied",
    sections: [
      {
        id: "about",
        title: "Overview",
        paragraphs: [
          "KyokaiLinux is Arch Linux with sane defaults baked in. It creates Btrfs subvolumes @, @home, @log, @pkg, and optional @snapshots with zstd:3 compression, plus a 1024 MiB EFI partition so two kernels fit comfortably.",
          "Locale and keyboard layout (us,ru Alt+Shift for RU) follow the installer language; wqy-microhei is installed only for JA/ZH. linux-firmware is split by GPU vendor, and mirrors are ranked by real HTTP TTFB ping (ms)."
        ],
        bullets: [
          "Limine bootloader (2s timeout) with snapshot entries and an in-RAM rescue shell (break=premount).",
          "Kernels: linux, linux-zen, linux-lts, or linux-cachyos, with optional backup linux-lts.",
          "Deterministic multi-DE/WM installation across 34 choices. Minimal WMs get lightweight tools while pure KDE Plasma keeps KWallet and native theming.",
          "Shared browser cookies and logins via gnome-keyring when mixing environments or using minimal WMs.",
          "The gaming preset installs matching lib32 GPU drivers (including lib32-vulkan-swrast on VMs and lib32-vulkan-nouveau), gaming tools, and Steam.",
          "Adaptive white fastfetch (small, medium, large) with bold hostname@username and OS Age, no :: or separator lines. Loaded from /etc/profile.d/ and ~/.bashrc; ~/.config/fastfetch/config.jsonc takes priority.",
          "96-kyokai-os-release.hook restores /usr/lib/os-release after filesystem package upgrades."
        ]
      },
      {
        id: "desktops",
        title: "Desktops and keybinds",
        paragraphs: [
          "Hyprland (0.57+, hyprland.lua) and labwc ship in a dark monochrome style with an Apps button (fuzzel), workspaces 1 2 3, clock, CPU, and RAM (used/total, %), with no IP or volume clutter. Dark GTK3/GTK4 styling (Adwaita-dark + gtk.css) makes pcmanfm dark out of the box."
        ],
        table: {
          headers: ["Shortcut", "labwc", "Hyprland"],
          rows: [
            ["Win + Enter", "Terminal", "Terminal"],
            ["Win + B", "Browser (kyokai-browser)", "Browser (kyokai-browser)"],
            ["Win + F", "App launcher (fuzzel)", "App launcher (fuzzel)"],
            ["Win + E", "File manager (pcmanfm)", "File manager"],
            ["Win + Q", "Close window", "Close window"],
            ["Win + M", "Maximize window", "Maximize window"],
            ["Win + Shift + F", "Fullscreen", "Fullscreen"],
            ["Print / Shift+Print", "Screenshot to clipboard", "Screenshot to clipboard"]
          ]
        },
        note: {
          title: "labwc desktop menu",
          body: "Right-clicking the desktop shows only Terminal, Reconfigure, and Exit."
        }
      },
      {
        id: "network",
        title: "Network: NetworkManager vs networkd + iwd",
        table: {
          headers: ["Option", "How it works", "When to pick it"],
          rows: [
            ["NetworkManager", "Daemon with tray applets, nmtui, and nmcli. Easy VPNs, proxies, and hot-plugging.", "Most desktops and laptops (~20–30 MB RAM)."],
            ["systemd-networkd + iwd", "DHCP/links via systemd-networkd, Wi-Fi via iwd (iwctl). Fewer background daemons.", "Minimal RAM footprint and plain text configs."]
          ]
        },
        note: {
          title: "MAC addresses",
          body: "NetworkManager uses wifi.scan-rand-mac-address=yes, wifi.cloned-mac-address=stable, and ethernet.cloned-mac-address=preserve. iwd uses AddressRandomization=once. systemd .link files set MACAddressPolicy=none so factory Ethernet MACs stay intact."
        }
      },
      {
        id: "gpu",
        title: "GPU drivers",
        paragraphs: [
          "The installer asks for the GPU vendor first, then lists matching drivers. With backup linux-lts + NVIDIA Open or Hybrid, it installs a single nvidia-open-dkms package plus headers for both kernels."
        ],
        table: {
          headers: ["Option", "Hardware", "Packages"],
          rows: [
            ["AMD Radeon", "All AMD GPUs and APUs.", "mesa, vulkan-radeon, xf86-video-amdgpu"],
            ["Intel Modern", "Broadwell (2015+), UHD, Iris Xe, Arc.", "mesa, vulkan-intel, intel-media-driver"],
            ["Intel Legacy", "Older Intel Gen4–Gen7.", "mesa, vulkan-intel, libva-intel-driver"],
            ["NVIDIA Open", "RTX 20/30/40/50 and GTX 16.", "nvidia-open* / nvidia-open-dkms, nvidia-utils, nvidia-settings, libva-nvidia-driver"],
            ["NVIDIA Nouveau", "Older GTX 700/900/1000 or open driver.", "mesa, vulkan-nouveau, xf86-video-nouveau"],
            ["Hybrid", "Intel/AMD iGPU + NVIDIA dGPU laptops.", "iGPU stack + NVIDIA Open"],
            ["VM", "QEMU/VirtIO, VMware, VirtualBox.", "mesa, vulkan-swrast + guest tools"]
          ]
        }
      },
      {
        id: "storage",
        title: "Local Wi-Fi storage (kyokai-storage)",
        paragraphs: [
          "Optional built-in LAN web share for photos, videos, notes, and files. Data lives in /srv/kyokai-storage (symlinked at ~/Storage) on port 8090, allowed in nftables only for private subnets (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16) and protected by token authentication (kyokai-storage token, HttpOnly cookie, and CSRF Origin check)."
        ],
        bullets: [
          "On first start with an empty folder, Photos, Videos, Notes, and Docs are created automatically. Inside folders, filter tabs sort by category.",
          "Borderless Pinterest-style masonry gallery for photos and videos. Filename, date, size, Download, Rename, Move, and Delete appear on click.",
          "Clipboard paste (Ctrl+V) uploads images, files, or quick text notes directly into the current folder.",
          "Inline text editor (Ctrl+S), HTTP Range video seeking, and sandboxed downloads (SVG/HTML forced as attachment)."
        ],
        codeBlocks: [
          {
            label: "Transfer storage to another PC",
            code: "kyokai-storage pack\nsudo kyokai-storage unpack kyokai-storage-YYYYMMDD.tar.zst"
          }
        ]
      },
      {
        id: "commands",
        title: "Commands",
        table: {
          headers: ["Command", "Purpose"],
          rows: [
            ["kyokai-storage [status|token]", "Show service state, LAN URL with ?token=, or print access token."],
            ["kyokai-storage pack [file.tar.zst]", "Archive storage into a portable tar.zst file (outside storage dir)."],
            ["sudo kyokai-storage unpack <file>", "Validate and extract an archive into storage on another PC."],
            ["sudo kyokai-storage enable|disable", "Toggle service and LAN nftables rule (:8090)."],
            ["kyokai-screenshot [region]", "Capture full screen or area to clipboard."],
            ["kyokai-doctor", "Check kernels, /boot, OOM, NTP, nftables, UEFI, keyring, Btrfs, SMART."],
            ["kyokai-status", "Show Btrfs flags, /boot free space, zram, orphans, .pacnew, services."],
            ["sudo kyokai-clean [--deep]", "Clean caches, journal, old Trash/thumbnails, flatpaks, orphans."],
            ["sudo kyokai-rollback <num>", "Promote Snapper snapshot #num to @."],
            ["sudo kyokai-boot-repair", "Clean duplicate UEFI entries, recreate entry, rebuild limine.conf."],
            ["sudo kyokai-mirrors", "Ping Arch mirrors (ms) and keep the top 5."],
            ["sudo kyokai-update [--check]", "Update kyokai-ctl and configs from GitHub Releases (SHA-256 verified, preserves local edits as .kyokainew)."],
            ["kyokai-fastfetch", "Run fastfetch with user config or adaptive logo."]
          ]
        }
      },
      {
        id: "qemu",
        title: "Run in QEMU",
        codeBlocks: [
          {
            label: "Create disk and NVRAM",
            code: "qemu-img create -f qcow2 kyokai-test.qcow2 32G\ncp /usr/share/edk2/x64/OVMF_VARS.4m.fd ./OVMF_VARS.fd"
          },
          {
            label: "Boot installer (UEFI)",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=./OVMF_VARS.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -cdrom out/kyokai-linux-*-x86_64.iso -boot d \\\n  -device virtio-vga-gl -display gtk,gl=on \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          },
          {
            label: "Boot installed system",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=./OVMF_VARS.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -device virtio-vga-gl -display gtk,gl=on \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          }
        ]
      },
      {
        id: "limits",
        title: "Known limits",
        bullets: [
          "match_snapshot_kernel matches by kernel family rather than exact version string. kyokai-rollback warns when snapshot modules diverge from /boot.",
          "nftables chain forward uses policy drop with ct state { established, related } accept; add explicit rules in /etc/nftables.conf for Docker, Podman, libvirt, Waydroid, SSH, mDNS, or KDE Connect.",
          "kyokai-update verifies SHA-256 checksums from GitHub Releases over HTTPS (no GPG signature yet) and preserves locally modified files.",
          "The [kyokai] pacman repo (out/repo/**) is currently published only as a GitHub Actions artifact."
        ]
      }
    ]
  },
  ja: {
    navLabel: "目次",
    title: "KyokaiLinux",
    lead: "Btrfs (zstd:3)・Limine・シンプルなコンソールインストーラーを備えた軽量 Arch Linux 構成。",
    meta: "1.1.5 · x86_64 · ISO ~678 MiB · BIOS / UEFI",
    copy: "コピー",
    copied: "完了",
    sections: [
      {
        id: "about",
        title: "概要",
        bullets: [
          "ESP は 1024 MiB。2 カーネル + initramfs を余裕をもって格納できます。",
          "複数 DE/WM を重複アプリなしで共存させ、gnome-keyring でブラウザの Cookie とログイン情報を共有します。",
          "ゲームプリセット有効時は Steam も自動で導入します。",
          "labwc は右クリックメニューを Terminal / Reconfigure / Exit のみに簡素化し、Win+Enter / Win+B / Win+Q / Win+F を標準設定。Hyprland 0.57 はモノクロの hyprland.lua + waybar を生成します。",
          "kyokai-storage はフォルダ優先表示・枠なし masonry ギャラリー・Ctrl+V 貼り付け・pack / unpack での一括移行に対応します。"
        ]
      }
    ]
  },
  es: {
    navLabel: "Secciones",
    title: "KyokaiLinux",
    lead: "Configuración ligera de Arch Linux con Btrfs (zstd:3), Limine e instalador en consola.",
    meta: "1.1.5 · x86_64 · ISO ~678 MiB · BIOS / UEFI",
    copy: "Copiar",
    copied: "Listo",
    sections: [
      {
        id: "about",
        title: "Resumen",
        bullets: [
          "ESP de 1024 MiB, selección de GPU en dos pasos y fix de nvidia-open-dkms con linux-lts.",
          "Varios entornos DE/WM sin duplicar apps, compartiendo sesiones de navegador mediante gnome-keyring.",
          "El perfil de juegos incluye Steam automáticamente.",
          "labwc usa menú mínimo (Terminal, Reconfigure, Exit) con Win+Enter, Win+B, Win+Q y Win+F; Hyprland 0.57 usa hyprland.lua y waybar monocromático.",
          "kyokai-storage ofrece vista por carpetas, galería masonry sin bordes, pegado Ctrl+V y transferencia con kyokai-storage pack / unpack."
        ]
      }
    ]
  },
  zh: {
    navLabel: "目录",
    title: "KyokaiLinux",
    lead: "基于 Arch Linux 的轻量配置，使用 Btrfs (zstd:3)、Limine 和简洁控制台安装器。",
    meta: "1.1.5 · x86_64 · ISO ~678 MiB · BIOS / UEFI",
    copy: "复制",
    copied: "已复制",
    sections: [
      {
        id: "about",
        title: "概述",
        bullets: [
          "ESP 1024 MiB，两步选择显卡驱动，修复备用 linux-lts + nvidia-open-dkms 冲突。",
          "多桌面环境去重共存，并通过 gnome-keyring 在 KDE、Hyprland 和 labwc 间共享浏览器 Cookie。",
          "开启游戏预设时会自动安装 Steam。",
          "labwc 精简右键菜单为 Terminal / Reconfigure / Exit，默认快捷键 Win+Enter / B / Q / F；Hyprland 0.57 使用单色 hyprland.lua 与 waybar。",
          "kyokai-storage 支持文件夹优先浏览、无边框瀑布流图库、Ctrl+V 剪贴板上传以及 pack / unpack 一键迁移。"
        ]
      }
    ]
  }
};

const ICON_SUN = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>';
const ICON_MOON = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>';

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

let currentLang = localStorage.getItem("kyokai_lang") || "ru";
if (!DOCS[currentLang]) currentLang = "ru";
let currentTheme = localStorage.getItem("kyokai_theme") || "dark";
if (currentTheme !== "light" && currentTheme !== "dark") currentTheme = "dark";

function applyTheme(theme) {
  currentTheme = theme;
  document.documentElement.dataset.theme = theme;
  localStorage.setItem("kyokai_theme", theme);
  document.getElementById("theme-toggle").innerHTML =
    theme === "dark" ? ICON_SUN : ICON_MOON;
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
  currentLang = DOCS[lang] ? lang : "ru";
  const data = DOCS[currentLang];
  document.documentElement.lang = currentLang;
  localStorage.setItem("kyokai_lang", currentLang);

  document.querySelectorAll(".lang-switch button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.lang === currentLang);
  });

  document.getElementById("nav-label").textContent = data.navLabel;
  document.getElementById("doc-title").textContent = data.title;
  document.getElementById("doc-lead").textContent = data.lead;
  document.getElementById("doc-meta").textContent = data.meta;
  document.getElementById("theme-toggle").innerHTML =
    currentTheme === "dark" ? ICON_SUN : ICON_MOON;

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
    if (sec.note) {
      const box = el("div", "note");
      box.appendChild(el("strong", "", sec.note.title + ": "));
      box.appendChild(document.createTextNode(sec.note.body));
      section.appendChild(box);
    }
    if (sec.codeBlocks) {
      sec.codeBlocks.forEach((item) => section.appendChild(buildCodeBlock(item, data)));
    }
    container.appendChild(section);
  });

  if (window._kyokaiSpy) window._kyokaiSpy.disconnect();
  if ("IntersectionObserver" in window) {
    const spy = new IntersectionObserver((entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          const id = entry.target.id;
          toc.querySelectorAll("a").forEach((a) => {
            a.classList.toggle("active", a.getAttribute("href") === "#" + id);
          });
        }
      }
    }, { rootMargin: "-15% 0px -70% 0px" });
    container.querySelectorAll(".doc-section").forEach((s) => spy.observe(s));
    window._kyokaiSpy = spy;
  }
}

document.querySelectorAll(".lang-switch button").forEach((btn) => {
  btn.addEventListener("click", () => render(btn.dataset.lang));
});

document.getElementById("theme-toggle").addEventListener("click", () => {
  applyTheme(currentTheme === "dark" ? "light" : "dark");
});

applyTheme(currentTheme);
render(currentLang);
