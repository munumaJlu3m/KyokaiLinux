const HANDBOOK = {
  en: {
    dir: "ltr",
    navLabel: "INDEX",
    eyebrow: "minimalist arch fork // btrfs zstd:3 // limine",
    lead: "A lean Arch Linux fork meant to be installed once and stay clean for years. Small netinstall ISO, Btrfs zstd:3, Limine bootloader, and safe Windows dual-boot.",
    ctaGithub: "GitHub Repo",
    ctaTelegram: "Telegram",
    ctaScreens: "Screenshots",
    sections: [
      {
        id: "overview",
        title: "Philosophy",
        paragraphs: [
          "Kyōkai [境界] means boundary or threshold. The idea is simple: give you a clean Arch system with sensible defaults, cut out the bloat, and automate the boring maintenance so it does not rot after a year of updates.",
          "The live system and installed OS stay strictly English-only (en_US.UTF-8) with no extra locale baggage. You pick your disk, kernel, GPU stack, environment, and user. That is it."
        ]
      },
      {
        id: "first-steps",
        title: "First Steps After Install",
        bullets: [
          "Log in to your desktop or TTY — the welcome screen shows community links once.",
          "Run kyokai-ctl status to check Btrfs mount flags, zram swap, and maintenance timers.",
          "Connect Wi-Fi or Ethernet through NetworkManager (nmcli device wifi connect or your DE panel).",
          "Audio works out of the box through PipeWire, WirePlumber, and sof-firmware."
        ],
        note: "Want to see the welcome card again anytime? Run kyokai-ctl welcome."
      },
      {
        id: "dualboot",
        title: "Dual-Boot & Real Rollback",
        paragraphs: [
          "If Windows is already on the drive, the installer detects its NTFS partition, recovery partition, and EFI System Partition automatically.",
          "In Free Space (Dual-Boot Safe) mode it leaves the Windows ESP completely untouched, creates a separate 512 MiB FAT32 boot partition inside the unallocated gap, installs Limine there, and adds a chainload entry for Windows Boot Manager.",
          "Before writing anything to disk (including before launching cfdisk), the installer backs up your partition table to /tmp/kyokai-rollback/. Cancelling with Esc, hitting Ctrl+C, or hitting an error restores the original table in reverse order."
        ],
        note: "If a live session ever gets interrupted hard, run kyokai-installer --recover or press R on the welcome screen."
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 & Staying Clean",
        bullets: [
          "Subvolumes: @ (/), @home (/home), @log (/var/log), @pkg (/var/cache/pacman/pkg), and optional @snapshots (/.snapshots).",
          "Mount flags: noatime,compress=zstd:3,space_cache=v2,discard=async.",
          "zram swap uses zstd compression and caps at 8 GiB.",
          "journald is capped at 128M system / 64M runtime.",
          "Pacman hook runs paccache -rk2 automatically after transactions.",
          "Timers handle weekly cleanup, monthly fstrim, monthly btrfs scrub, and filtered balance.",
          "Optional Snapper pre/post pacman snapshots keep NUMBER_LIMIT=5 so they never fill your disk."
        ]
      },
      {
        id: "limine",
        title: "Limine Bootloader",
        paragraphs: [
          "Kyōkai [境界] ships Limine only for both UEFI and Legacy BIOS. Its config lives on the 512 MiB FAT32 boot partition at /boot/limine.conf.",
          "Whenever a kernel, microcode package, or Limine itself updates, a pacman hook calls kyokai-ctl limine-sync to rebuild /boot/limine.conf from /etc/kyokai/boot.json without losing your Windows entry."
        ]
      },
      {
        id: "drivers",
        title: "Graphics & Environments",
        paragraphs: [
          "During setup, lspci detects your GPU and suggests the matching driver stack: AMD (mesa + vulkan-radeon), Intel (modern or legacy), NVIDIA Open (with nvidia-open-dkms on linux-zen), nouveau, hybrid laptops, or VM guest stacks (QEMU, VMware, VirtualBox).",
          "You can choose from 34 verified environments including Minimal TTY, KDE Plasma, GNOME, COSMIC, Xfce, Cinnamon, MATE, Budgie, LXQt, LXDE, Hyprland, Niri, Sway, River, Labwc, i3, bspwm, Awesome, Qtile, XMonad, Openbox, and more."
        ]
      },
      {
        id: "commands",
        title: "kyokai-ctl Cheat Sheet",
        commands: [
          ["kyokai-ctl status", "Show root mount flags, zram swap, and active timers"],
          ["kyokai-ctl clean", "Prune pacman cache, vacuum logs, list orphan packages"],
          ["kyokai-ctl snapshot-list", "Display Snapper root snapshots if enabled"],
          ["kyokai-ctl limine-sync", "Regenerate /boot/limine.conf safely"],
          ["kyokai-ctl welcome", "Show links and quick start notice again"]
        ]
      },
      {
        id: "community",
        title: "Links & Community",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Source code, issues, and ISO workflow"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Screenshots", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU boot and installer captures"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Invite link coming soon"]
        ]
      }
    ]
  },
  ru: {
    dir: "ltr",
    navLabel: "РАЗДЕЛЫ",
    eyebrow: "минималистичный форк arch // btrfs zstd:3 // limine",
    lead: "Лёгкий форк Arch Linux, который ставится один раз и не превращается в помойку спустя годы. Маленький netinstall ISO, Btrfs zstd:3, загрузчик Limine и безопасный дуалбут с Windows.",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "Скриншоты",
    sections: [
      {
        id: "overview",
        title: "Философия",
        paragraphs: [
          "Kyōkai [境界] переводится как «граница» или «рубеж». Идея простая: чистый Arch Linux без мусора, с вменяемыми настройками из коробки и автоматическим обслуживанием, чтобы система не разрасталась спустя годы обновлений.",
          "Сама ОС строго на английском языке (en_US.UTF-8) без лишних локалей. Во время установки выбираешь только диск, ядро, драйвер видеокарты, окружение и пользователя."
        ]
      },
      {
        id: "first-steps",
        title: "Что делать после установки",
        bullets: [
          "При первом входе на рабочий стол или в TTY система покажет приветствие со ссылками на ресурсы.",
          "Выполни kyokai-ctl status, чтобы проверить опции Btrfs, zram и таймеры.",
          "Подключи Wi-Fi или кабель через NetworkManager (nmcli device wifi connect или виджет DE).",
          "Звук работает сразу из коробки через PipeWire, WirePlumber и sof-firmware."
        ],
        note: "Открыть приветствие повторно можно командой kyokai-ctl welcome."
      },
      {
        id: "dualboot",
        title: "Дуалбут с Windows и откат",
        paragraphs: [
          "Если на диске уже стоит Windows, установщик сам находит её NTFS-раздел, раздел восстановления и Windows ESP.",
          "В режиме Free Space (Dual-Boot Safe) Windows ESP вообще не трогается и не форматируется. В неразмеченной области создаётся отдельный 512 MiB FAT32 раздел под Limine и ядро, плюс автоматически добавляется пункт загрузки Windows.",
          "Перед любыми правками диска (включая запуск cfdisk) таблица разделов бэкапится в /tmp/kyokai-rollback/. Отмена по Esc, Ctrl+C или любая ошибка откатывает разметку обратно в обратном порядке."
        ],
        note: "Если live-сессия оборвалась жёстко, запусти kyokai-installer --recover или нажми R на стартовом экране."
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 и чистота системы",
        bullets: [
          "Сабвольюмы: @ (/), @home (/home), @log (/var/log), @pkg (/var/cache/pacman/pkg) и опционально @snapshots (/.snapshots).",
          "Флаги монтирования: noatime,compress=zstd:3,space_cache=v2,discard=async.",
          "zram swap со сжатием zstd и лимитом 8 GiB.",
          "Лимит логов journald: 128M на диске и 64M в памяти.",
          "Pacman-хук автоматически выполняет paccache -rk2 после операций с пакетами.",
          "Таймеры запускают еженедельную чистку, ежемесячный fstrim, scrub и фильтрованный balance.",
          "Опциональный Snapper хранит снэпшоты до/после обновлений со строгим лимитом NUMBER_LIMIT=5."
        ]
      },
      {
        id: "limine",
        title: "Загрузчик Limine",
        paragraphs: [
          "Используется только Limine — для UEFI и Legacy BIOS. Его конфиг лежит на 512 MiB FAT32 разделе в /boot/limine.conf.",
          "При обновлении ядра, микрокода или самого Limine pacman-хук вызывает kyokai-ctl limine-sync и аккуратно обновляет конфиг из /etc/kyokai/boot.json, не теряя запись Windows."
        ]
      },
      {
        id: "drivers",
        title: "Видеокарты и окружения",
        paragraphs: [
          "lspci определяет видеокарту и сам предлагает стек: AMD (mesa + vulkan-radeon), Intel (современные или старые), NVIDIA Open (с nvidia-open-dkms для linux-zen), nouveau, гибридные ноутбуки и VM (QEMU, VMware, VirtualBox).",
          "В каталоге 34 проверенных окружения: Minimal TTY, KDE Plasma, GNOME, COSMIC, Xfce, Cinnamon, MATE, Budgie, LXQt, LXDE, Hyprland, Niri, Sway, River, Labwc, i3, bspwm, Awesome, Qtile, XMonad, Openbox и другие."
        ]
      },
      {
        id: "commands",
        title: "Команды kyokai-ctl",
        commands: [
          ["kyokai-ctl status", "Состояние Btrfs, zram и таймеров"],
          ["kyokai-ctl clean", "Очистка кэша pacman, логов и проверка сирот"],
          ["kyokai-ctl snapshot-list", "Список снэпшотов Snapper"],
          ["kyokai-ctl limine-sync", "Пересборка /boot/limine.conf без потери Windows"],
          ["kyokai-ctl welcome", "Показать экран приветствия и ссылки"]
        ]
      },
      {
        id: "community",
        title: "Ссылки и сообщество",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Исходный код, issues и CI"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Скриншоты", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "Скрины из QEMU"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Ссылка появится скоро"]
        ]
      }
    ]
  },
  ja: {
    dir: "ltr",
    navLabel: "目次",
    eyebrow: "ミニマル Arch フォーク // btrfs zstd:3 // limine",
    lead: "一度インストールすれば何年経っても散らからない軽量な Arch Linux フォーク。小さな netinstall ISO、Btrfs zstd:3、Limine、安全な Windows デュアルブートを備えています。",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "スクリーンショット",
    sections: [
      {
        id: "overview",
        title: "理念",
        paragraphs: [
          "Kyōkai [境界] はシンプルで安定した Arch Linux 環境を目指しています。不要な構成を省き、定期的なメンテナンスを自動化することで長期運用でも軽さを保ちます。",
          "OS 本体は en_US.UTF-8 のみです。インストール時に選ぶのはディスク、カーネル、GPU ドライバ、デスクトップ環境、ユーザーだけです。"
        ]
      },
      {
        id: "first-steps",
        title: "インストール直後にすること",
        bullets: [
          "初回ログイン時に TTY またはデスクトップで案内リンクが表示されます。",
          "kyokai-ctl status で Btrfs のマウント設定、zram、タイマーを確認できます。",
          "NetworkManager から Wi-Fi または有線接続を設定します。",
          "音声は PipeWire、WirePlumber、sof-firmware によりすぐ使えます。"
        ],
        note: "案内をもう一度見たいときは kyokai-ctl welcome を実行します。"
      },
      {
        id: "dualboot",
        title: "デュアルブートとロールバック",
        paragraphs: [
          "Windows の NTFS、回復領域、ESP を自動検出し、空き領域モードでは Windows ESP に一切触れずにインストールできます。",
          "空き領域の先頭に専用の 512 MiB FAT32 ブートパーティションを作成し、Limine の Windows チェーンロード項目を自動追加します。",
          "ディスク変更や cfdisk 起動の前にパーティションテーブルを /tmp/kyokai-rollback/ にバックアップするため、Esc による中断やエラー時は元の状態へ戻せます。"
        ],
        note: "作業が強制終了された場合は kyokai-installer --recover または起動画面の R キーで復元できます。"
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 と自動整理",
        bullets: [
          "サブボリューム: @、@home、@log、@pkg、任意の @snapshots。",
          "マウントオプション: noatime,compress=zstd:3,space_cache=v2,discard=async。",
          "zram swap (zstd、最大 8 GiB)。",
          "journald は 128M に制限。",
          "pacman フックで paccache -rk2 を自動実行。",
          "週次クリーンアップ、月次 fstrim / scrub / balance をタイマー実行。",
          "任意の Snapper スナップショットは NUMBER_LIMIT=5 に制限。"
        ]
      },
      {
        id: "limine",
        title: "Limine ブートローダー",
        paragraphs: [
          "UEFI と Legacy BIOS の両方を Limine だけで扱います。設定は /boot/limine.conf に置かれます。",
          "カーネル更新時には pacman フックが kyokai-ctl limine-sync を呼び、Windows エントリーを保持したまま再生成します。"
        ]
      },
      {
        id: "drivers",
        title: "GPU と環境カタログ",
        paragraphs: [
          "lspci で GPU を自動検出し、AMD、Intel、NVIDIA Open、nouveau、ハイブリッド、VM 向けドライバを提案します。",
          "Minimal TTY、KDE Plasma、GNOME、COSMIC、Xfce、Hyprland、Niri、Sway、i3、bspwm、Openbox など 34 種類から選択可能です。"
        ]
      },
      {
        id: "commands",
        title: "kyokai-ctl コマンド",
        commands: [
          ["kyokai-ctl status", "Btrfs・zram・タイマーの確認"],
          ["kyokai-ctl clean", "キャッシュ・ログ整理と不要パッケージ表示"],
          ["kyokai-ctl snapshot-list", "Snapper スナップショット一覧"],
          ["kyokai-ctl limine-sync", "/boot/limine.conf を安全に再生成"],
          ["kyokai-ctl welcome", "ウェルカム案内を再表示"]
        ]
      },
      {
        id: "community",
        title: "リンク",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "ソースコードと CI"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Screenshots", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU スクリーンショット"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "招待リンクは準備中"]
        ]
      }
    ]
  },
  es: {
    dir: "ltr",
    navLabel: "ÍNDICE",
    eyebrow: "fork minimalista de arch // btrfs zstd:3 // limine",
    lead: "Un fork ligero de Arch Linux pensado para instalarse una vez y mantenerse limpio durante años. ISO pequeña, Btrfs zstd:3, Limine y dual-boot seguro con Windows.",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "Capturas",
    sections: [
      {
        id: "overview",
        title: "Filosofía",
        paragraphs: [
          "Kyōkai [境界] significa límite o frontera. La meta es sencilla: un Arch Linux limpio, sin relleno y con mantenimiento automático para que no se llene de basura con el tiempo.",
          "El sistema operativo es solo en inglés (en_US.UTF-8). Durante la instalación solo eliges disco, kernel, drivers de GPU, entorno y usuario."
        ]
      },
      {
        id: "first-steps",
        title: "Primeros pasos",
        bullets: [
          "En el primer inicio de sesión en TTY o escritorio verás la bienvenida con los enlaces.",
          "Ejecuta kyokai-ctl status para revisar Btrfs, zram y los temporizadores.",
          "Conecta Wi-Fi o cable con NetworkManager.",
          "El audio funciona desde el primer arranque con PipeWire, WirePlumber y sof-firmware."
        ],
        note: "Puedes volver a ver la bienvenida con kyokai-ctl welcome."
      },
      {
        id: "dualboot",
        title: "Dual-Boot y rollback real",
        paragraphs: [
          "El instalador detecta Windows NTFS, recuperación y su partición ESP automáticamente.",
          "En el modo Free Space (Dual-Boot Safe) la ESP de Windows no se toca ni se formatea. Se crea una partición FAT32 propia de 512 MiB dentro del espacio libre y Limine añade el arranque de Windows.",
          "Antes de escribir nada en el disco (o abrir cfdisk), se guarda una copia de la tabla de particiones en /tmp/kyokai-rollback/. Si cancelas con Esc o ocurre un error, se restaura la tabla original."
        ],
        note: "Si una sesión live se interrumpe de golpe, usa kyokai-installer --recover o pulsa R al inicio."
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 y limpieza",
        bullets: [
          "Subvolúmenes: @, @home, @log, @pkg y @snapshots opcional.",
          "Opciones: noatime,compress=zstd:3,space_cache=v2,discard=async.",
          "zram swap con zstd limitado a 8 GiB.",
          "journald limitado a 128M.",
          "Hook de pacman que ejecuta paccache -rk2 automáticamente.",
          "Temporizadores de limpieza semanal, fstrim mensual, scrub y balance filtrado.",
          "Snapper opcional con NUMBER_LIMIT=5 para evitar que crezca sin control."
        ]
      },
      {
        id: "limine",
        title: "Gestor Limine",
        paragraphs: [
          "Solo Limine para UEFI y Legacy BIOS. Su archivo vive en /boot/limine.conf dentro de la partición FAT32.",
          "Al actualizar kernel o microcódigo, un hook llama a kyokai-ctl limine-sync y conserva la entrada de Windows."
        ]
      },
      {
        id: "drivers",
        title: "GPU y entornos",
        paragraphs: [
          "lspci detecta tu GPU y sugiere el perfil: AMD, Intel, NVIDIA Open, nouveau, portátiles híbridos o máquinas virtuales.",
          "Hay 34 entornos verificados: Minimal TTY, KDE, GNOME, COSMIC, Xfce, Cinnamon, MATE, Budgie, LXQt, LXDE, Hyprland, Niri, Sway, i3, bspwm, Openbox y más."
        ]
      },
      {
        id: "commands",
        title: "Comandos kyokai-ctl",
        commands: [
          ["kyokai-ctl status", "Estado de Btrfs, zram y temporizadores"],
          ["kyokai-ctl clean", "Limpia caché, logs y lista paquetes huérfanos"],
          ["kyokai-ctl snapshot-list", "Lista los snapshots de Snapper"],
          ["kyokai-ctl limine-sync", "Regenera /boot/limine.conf de forma segura"],
          ["kyokai-ctl welcome", "Muestra la bienvenida de nuevo"]
        ]
      },
      {
        id: "community",
        title: "Comunidad",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Código fuente y CI"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Capturas", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "Capturas en QEMU"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Enlace disponible pronto"]
        ]
      }
    ]
  },
  zh: {
    dir: "ltr",
    navLabel: "目录",
    eyebrow: "极简 Arch 分支 // btrfs zstd:3 // limine",
    lead: "一个精简的 Arch Linux 分支，安装一次即可长期保持干净。小体积 netinstall ISO、Btrfs zstd:3、Limine 引导与安全的 Windows 双系统。",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "截图",
    sections: [
      {
        id: "overview",
        title: "理念",
        paragraphs: [
          "Kyōkai [境界] 意为边界。目标很简单：去掉冗余，提供可靠的默认设置和自动维护，让系统使用多年依然轻快。",
          "系统本身仅保留英文环境 (en_US.UTF-8)。安装过程只需选择磁盘、内核、显卡驱动、桌面环境和用户。"
        ]
      },
      {
        id: "first-steps",
        title: "安装后第一步",
        bullets: [
          "首次登录 TTY 或桌面时会显示欢迎信息与社区链接。",
          "运行 kyokai-ctl status 检查 Btrfs 挂载参数、zram 和定时器。",
          "使用 NetworkManager 连接 Wi-Fi 或有线网络。",
          "音频通过 PipeWire、WirePlumber 和 sof-firmware 开箱即用。"
        ],
        note: "随时运行 kyokai-ctl welcome 即可再次查看欢迎界面。"
      },
      {
        id: "dualboot",
        title: "双系统与可靠回滚",
        paragraphs: [
          "如果磁盘已有 Windows，安装器会自动识别 NTFS 分区、恢复分区和 Windows ESP。",
          "在 Free Space (Dual-Boot Safe) 模式下完全不修改 Windows ESP，而是在未分配空间中新建独立的 512 MiB FAT32 启动分区并添加 Windows 引导项。",
          "在写入磁盘或启动 cfdisk 前会先将分区表备份到 /tmp/kyokai-rollback/。按 Esc 取消或出错时会自动按逆序还原。"
        ],
        note: "若 live 环境意外中断，可运行 kyokai-installer --recover 或在欢迎界面按 R 恢复。"
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 与长期精简",
        bullets: [
          "子卷布局：@、@home、@log、@pkg，以及可选的 @snapshots。",
          "挂载参数：noatime,compress=zstd:3,space_cache=v2,discard=async。",
          "使用 zstd 压缩的 zram swap，上限 8 GiB。",
          "journald 日志上限 128M。",
          "pacman 钩子自动执行 paccache -rk2。",
          "定时器负责每周清理、每月 fstrim、scrub 与过滤 balance。",
          "可选 Snapper 快照默认限制 NUMBER_LIMIT=5。"
        ]
      },
      {
        id: "limine",
        title: "Limine 引导器",
        paragraphs: [
          "同时为 UEFI 和 Legacy BIOS 使用 Limine。配置位于 FAT32 启动分区的 /boot/limine.conf。",
          "内核或微码更新时，pacman 钩子会自动运行 kyokai-ctl limine-sync 并保留 Windows 启动项。"
        ]
      },
      {
        id: "drivers",
        title: "显卡与桌面环境",
        paragraphs: [
          "通过 lspci 自动检测显卡并推荐 AMD、Intel、NVIDIA Open、nouveau、双显卡或虚拟机驱动。",
          "内置 34 个已验证环境：Minimal TTY、KDE Plasma、GNOME、COSMIC、Xfce、Hyprland、Niri、Sway、i3、bspwm、Openbox 等。"
        ]
      },
      {
        id: "commands",
        title: "kyokai-ctl 命令",
        commands: [
          ["kyokai-ctl status", "查看 Btrfs、zram 与定时器状态"],
          ["kyokai-ctl clean", "清理缓存、日志并列出孤立包"],
          ["kyokai-ctl snapshot-list", "查看 Snapper 快照"],
          ["kyokai-ctl limine-sync", "安全重新生成 /boot/limine.conf"],
          ["kyokai-ctl welcome", "再次显示欢迎信息"]
        ]
      },
      {
        id: "community",
        title: "社区链接",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "源码与 CI"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["截图", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU 启动与安装器截图"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "邀请链接即将上线"]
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

function render(lang) {
  const data = HANDBOOK[lang] || HANDBOOK.en;
  document.documentElement.lang = lang;
  document.documentElement.dir = data.dir;
  localStorage.setItem("kyokai_lang", lang);

  document.querySelectorAll(".lang-switch button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.lang === lang);
  });

  document.getElementById("nav-label").textContent = data.navLabel;
  document.getElementById("hero-eyebrow").textContent = data.eyebrow;
  document.getElementById("hero-lead").textContent = data.lead;
  document.getElementById("cta-github").textContent = data.ctaGithub;
  document.getElementById("cta-telegram").textContent = data.ctaTelegram;
  document.getElementById("cta-screens").textContent = data.ctaScreens;

  const toc = document.getElementById("toc");
  const container = document.getElementById("sections");
  toc.innerHTML = "";
  container.innerHTML = "";

  data.sections.forEach((sec) => {
    const link = el("a", "", sec.title);
    link.href = "#" + sec.id;
    toc.appendChild(link);

    const card = el("section", "card");
    card.id = sec.id;

    const h2 = el("h2");
    h2.appendChild(el("span", "marker", "::"));
    h2.appendChild(document.createTextNode(sec.title));
    card.appendChild(h2);

    if (sec.paragraphs) {
      sec.paragraphs.forEach((p) => card.appendChild(el("p", "", p)));
    }

    if (sec.bullets) {
      const ul = el("ul");
      sec.bullets.forEach((item) => ul.appendChild(el("li", "", item)));
      card.appendChild(ul);
    }

    if (sec.commands) {
      const grid = el("div", "code-grid");
      sec.commands.forEach(([cmd, desc]) => {
        const row = el("div", "cmd-row");
        row.appendChild(el("code", "", cmd));
        row.appendChild(el("span", "", desc));
        grid.appendChild(row);
      });
      card.appendChild(grid);
    }

    if (sec.links) {
      const grid = el("div", "link-list");
      sec.links.forEach(([name, href, sub]) => {
        const a = el("a", "link-box");
        a.href = href;
        a.target = "_blank";
        a.rel = "noopener";
        a.appendChild(document.createTextNode(name));
        a.appendChild(el("small", "", sub));
        grid.appendChild(a);
      });
      card.appendChild(grid);
    }

    if (sec.note) {
      card.appendChild(el("div", "note", sec.note));
    }

    container.appendChild(card);
  });
}

document.querySelectorAll(".lang-switch button").forEach((btn) => {
  btn.addEventListener("click", () => render(btn.dataset.lang));
});

const saved = localStorage.getItem("kyokai_lang");
const initial = saved && HANDBOOK[saved] ? saved : "en";
render(initial);
