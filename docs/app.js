const HANDBOOK = {
  en: {
    navLabel: "Contents",
    pill: "KyokaiLinux 1.1.1 · Btrfs zstd:3 · Limine",
    lead: "A clean Arch Linux fork tuned for low RAM, gaming responsiveness, and years of clutter-free operation. Monochrome step-by-step installer, safe Windows dual-boot, and direct GitHub updates.",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "Screenshots",
    themeLight: "Light",
    themeDark: "Dark",
    sections: [
      {
        id: "overview",
        title: "Overview",
        paragraphs: [
          "KyokaiLinux is Arch Linux stripped to practical defaults. The live ISO stays around 544 MiB with zstd level 22 SquashFS compression, split network firmware, and no GUI bloat.",
          "The installed OS uses en_US.UTF-8 with wqy-microhei bundled so desktop terminals render CJK glyphs cleanly. The installer and this handbook support five languages."
        ]
      },
      {
        id: "installer",
        title: "Step-by-step installer",
        bullets: [
          "One question per screen inside a centered black-and-white dialog — no ASCII art or bottom hint clutter.",
          "Kernels: linux, linux-zen, linux-lts, or linux-cachyos (with optional backup linux-lts safety net).",
          "Multi-select environments: pick one or several of 34 DEs/WMs (Space toggles, Enter continues). Only one display manager is enabled to avoid conflicts.",
          "Two-step timezone picker: choose continent/region first, then city (or UTC directly).",
          "Network stack choice: NetworkManager (default) or systemd-networkd + iwd (saves ~35-50 MiB RAM on desktops).",
          "Optional Gaming preset: enables [multilib] and installs gamemode, mangohud, lib32 Vulkan/GPU libraries, and scx-scheds (on linux-cachyos).",
          "Download mirrors ranked by real 2 MiB download speed (MB/s), not HEAD ping.",
          "Safe Windows dual-boot: leaves Windows NTFS, Recovery, and ESP untouched, and restores partition table backups on cancel or error."
        ]
      },
      {
        id: "kernels",
        title: "Kernels & custom gaming build",
        bullets: [
          "linux — stock Arch kernel, broadest compatibility, prebuilt nvidia-open.",
          "linux-zen — desktop latency tuning; uses nvidia-open-dkms on NVIDIA.",
          "linux-lts — long-term stability branch with nvidia-open-lts.",
          "linux-cachyos — BORE scheduler, HZ=1000, MGLRU, NTSYNC, BBR, and prebuilt linux-cachyos-nvidia-open.",
          "Personal gaming recipe: kernel/gaming-10400f/config.fragment + scripts/build-gaming-kernel.sh (and manual GitHub Actions workflow build-gaming-kernel.yml) tuned for desktop i5-10400F, RTX 3050, 16 GB RAM, and wired Ethernet."
        ]
      },
      {
        id: "optimization",
        title: "Low RAM, responsiveness & longevity",
        bullets: [
          "Btrfs zstd:3 subvolumes (@, @home, @log, @pkg, optional @snapshots) with noatime,space_cache=v2, kernel-matched Snapper entries via btrfs-ro-overlay, and an in-RAM Limine rescue shell (break=premount).",
          "Fast boot & privacy: Limine timeout 2s, nowatchdog, NetworkManager/networkd wait-online disabled, fsck skipped on Btrfs, MAC randomization enabled by default for Wi-Fi and Ethernet (set preserve if you need static router DHCP reservations).",
          "Security & low RAM: zero-overhead nftables firewall (input drop, lo/established/icmp/DHCP allowed), systemd-timesyncd NTP enabled, adaptive low-RAM drop-ins (*-lowram.conf, preserved across kyokai-update), coredumpd off, NAutoVTs=2, anchored earlyoom protecting compositors/games/pipewire/dbus while preferring steamwebhelper & browsers.",
          "Kernel & network sysctl: dirty_bytes=256M (64M <4 GiB), min_free_kbytes=64M (16M <4 GiB), vfs_cache_pressure=65 (100 <4 GiB), compaction_proactiveness=0, split_lock_mitigate=0, TCP BBR + fq, tcp_fastopen=3.",
          "Automatic upkeep: journald 128M (24M runtime <4 GiB), /var/tmp 7d cleanup, /boot free-space hook (< 60 MiB aborts), paccache -rk2 on Install/Upgrade, idle-priority scrub & smart balance (<20% unallocated), weekly Trash/thumbnails cleanup + auto-exported package list in /var/lib/kyokai/packages-latest.txt."
        ]
      },
      {
        id: "commands",
        title: "Commands & updates without reinstalling",
        paragraphs: [
          "Run sudo kyokai-update to pull fresh scripts, hooks, sysctl, udev rules, timers, and fastfetch configs straight from GitHub — no VPS required."
        ],
        commands: [
          ["kyokai-doctor", "3-5yr health: btrfs errors, scrub age, SMART, keyring age, UEFI, caches"],
          ["kyokai-status", "Btrfs flags, /boot, zram, orphans, critical .pacnew, failed units, services"],
          ["sudo kyokai-clean [--deep]", "Prune cache, logs, >30d thumbnails/Trash, unused flatpaks & orphans"],
          ["kyokai-export [file]", "Save native (-Qqen) and foreign (-Qqem) package lists"],
          ["sudo kyokai-restore <file>", "Reinstall packages from an exported list"],
          ["sudo kyokai-rollback <num>", "Promote Snapper snapshot to @ (works inside RAM overlay, keeps 2 @.broken)"],
          ["sudo kyokai-boot-repair", "Recreate UEFI Kyokai entry and rebuild limine.conf"],
          ["kyokai-news", "Check Arch Linux RSS news for manual intervention"],
          ["sudo kyokai-mirrors", "Atomically rank top 5 mirrors by download speed"],
          ["sudo kyokai-limine", "Scan all kernels + matched snapshots + RAM rescue shell"],
          ["sudo kyokai-balance", "Smart Btrfs balance only when unallocated < 20%"],
          ["sudo kyokai-nodatacow <dir>", "Disable CoW (+C) for VM images, DBs, or torrents"],
          ["sudo kyokai-update", "Update configs with backup (preserves *-lowram.conf drop-ins)"]
        ]
      },
      {
        id: "community",
        title: "Community",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Source code, releases, and CI builds"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Screenshots", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU BIOS, UEFI, and installer captures"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Invite link coming soon"]
        ]
      }
    ]
  },
  ru: {
    navLabel: "Содержание",
    pill: "KyokaiLinux 1.1.1 · Btrfs zstd:3 · Limine",
    lead: "Минималистичный форк Arch Linux под малый расход RAM, плавные игры и долгие годы работы без засорения. Пошаговый чёрно-белый установщик, безопасный дуалбут с Windows и обновления прямо с GitHub.",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "Скриншоты",
    themeLight: "Светлая",
    themeDark: "Тёмная",
    sections: [
      {
        id: "overview",
        title: "О системе",
        paragraphs: [
          "KyokaiLinux — это чистый Arch Linux с продуманными дефолтами. Live-ISO весит около 544 МБ благодаря SquashFS zstd -22, раздельным Wi-Fi/Ethernet прошивкам и удалению лишних локалей и доков.",
          "Система работает на en_US.UTF-8 со встроенным wqy-microhei (на десктопе нет квадратиков), а установщик и этот хендбук переведены на 5 языков."
        ]
      },
      {
        id: "installer",
        title: "Пошаговый установщик",
        bullets: [
          "Один вопрос на экран по центру в строгом чёрно-белом стиле, без артов и лишних подсказок снизу.",
          "Ядра: linux, linux-zen, linux-lts или linux-cachyos (с опцией добавить запасное linux-lts).",
          "Выбор нескольких окружений и WM сразу из 34 вариантов (Пробел отмечает, Enter идёт дальше). Включается только один display manager.",
          "Часовой пояс в 2 шага: сначала континент/регион, затем город (либо сразу UTC).",
          "Выбор сети: NetworkManager (по умолчанию) или systemd-networkd + iwd (экономит ~35-50 МБ RAM на десктопе).",
          "Игровой пресет: включает [multilib] и ставит gamemode, mangohud, lib32-библиотеки Vulkan/GPU и scx-scheds (на linux-cachyos).",
          "Зеркала проверяются по реальной скорости скачивания фрагмента 2 МБ (MB/s), а не по пингу.",
          "Безопасный дуалбут с Windows: разделы Windows NTFS, Recovery и ESP не трогаются, при отмене или ошибке таблица откатывается."
        ]
      },
      {
        id: "kernels",
        title: "Ядра и личная сборка под игры",
        bullets: [
          "linux — стандартное ядро Arch, максимальная совместимость, готовый nvidia-open.",
          "linux-zen — десктопный тюнинг отзывчивости; для NVIDIA использует nvidia-open-dkms.",
          "linux-lts — долгоживущая стабильная ветка с nvidia-open-lts.",
          "linux-cachyos — планировщик BORE, HZ=1000, MGLRU, NTSYNC, BBR и готовый linux-cachyos-nvidia-open.",
          "Конфиг под i5-10400F + RTX 3050 + 16 GB RAM + Ethernet: kernel/gaming-10400f/config.fragment, scripts/build-gaming-kernel.sh и ручной workflow build-gaming-kernel.yml в GitHub Actions."
        ]
      },
      {
        id: "optimization",
        title: "Мало RAM, плавность и чистота годами",
        bullets: [
          "Btrfs zstd:3 (@, @home, @log, @pkg, опционально @snapshots), снэпшоты с подбором совпадающего ядра через btrfs-ro-overlay и RAM rescue shell прямо в Limine (break=premount).",
          "Быстрый старт и приватность: Limine timeout 2s, nowatchdog, отключены wait-online у NetworkManager/networkd, без fsck на Btrfs, рандомизация MAC для Wi-Fi и Ethernet (можно переключить на preserve в конфиге).",
          "Защита и минимум RAM: ядерный файрвол nftables (0 МБ RAM, input drop, разрешены lo/established/icmp/DHCP), NTP systemd-timesyncd, отдельные drop-in *-lowram.conf (не затираются при kyokai-update), coredumpd выключен, NAutoVTs=2, заякоренный earlyoom (берегёт игры/WM/pipewire, предпочитает steamwebhelper и браузеры).",
          "Sysctl: dirty_bytes=256M (64M <4 ГБ), min_free_kbytes=64M (16M <4 ГБ), vfs_cache_pressure=65 (100 <4 ГБ), compaction_proactiveness=0, split_lock_mitigate=0, TCP BBR + fq, tcp_fastopen=3.",
          "Автоуборка: journald 128M (24M runtime <4 ГБ), /var/tmp 7d, хук /boot (< 60 МБ блокирует апдейт ядра), paccache -rk2 на Install/Upgrade, разнесённые idle-таймеры scrub и balance (<20% unallocated), еженедельная чистка Trash/миниатюр и автобэкап списка пакетов в /var/lib/kyokai/packages-latest.txt."
        ]
      },
      {
        id: "commands",
        title: "Команды и обновления без переустановки",
        paragraphs: [
          "Команда sudo kyokai-update подтягивает свежие скрипты, хуки, sysctl, udev-правила, таймеры и fastfetch прямо с GitHub (VPS не нужен)."
        ],
        commands: [
          ["kyokai-doctor", "Проверка на 3-5 лет: ошибки btrfs, scrub, SMART, keyring, UEFI, кэши"],
          ["kyokai-status", "Btrfs, /boot, zram, сироты, критичные .pacnew, failed-юниты, службы"],
          ["sudo kyokai-clean [--deep]", "Чистка кэша, логов, Trash/миниатюр >30 дн., неиспользуемых flatpak и сирот"],
          ["kyokai-export [файл]", "Сохранить списки native (-Qqen) и foreign (-Qqem) пакетов"],
          ["sudo kyokai-restore <файл>", "Восстановить пакеты из сохранённого списка"],
          ["sudo kyokai-rollback <num>", "Сделать снэпшот рабочим @ (работает из оверлея, хранит 2 @.broken)"],
          ["sudo kyokai-boot-repair", "Восстановить запись UEFI Kyokai и limine.conf"],
          ["kyokai-news", "Проверить новости Arch на manual intervention"],
          ["sudo kyokai-mirrors", "Атомарно выбрать топ-5 зеркал по реальной скорости"],
          ["sudo kyokai-limine", "Сканировать все ядра + снэпшоты + RAM rescue shell"],
          ["sudo kyokai-balance", "Умный Btrfs balance только при unallocated < 20%"],
          ["sudo kyokai-nodatacow <dir>", "Отключить CoW (+C) для VM-образов, БД и торрентов"],
          ["sudo kyokai-update", "Обновить конфиги с бэкапом (не трогает *-lowram.conf)"]
        ]
      },
      {
        id: "community",
        title: "Сообщество",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Исходники, релизы и CI"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Скриншоты", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "Снимки из QEMU"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Ссылка скоро появится"]
        ]
      }
    ]
  },
  ja: {
    navLabel: "目次",
    pill: "KyokaiLinux 1.1.1 · Btrfs zstd:3 · Limine",
    lead: "省メモリ・ゲーム応答性・長期運用を重視した軽量 Arch Linux フォーク。モノクロのステップ式インストーラー、安全なデュアルブート、GitHub 経由の更新機能。",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "スクリーンショット",
    themeLight: "ライト",
    themeDark: "ダーク",
    sections: [
      {
        id: "overview",
        title: "概要",
        paragraphs: [
          "zstd レベル 22 圧縮で約 544 MiB のライブ ISO。OS は en_US.UTF-8 ですが wqy-microhei を標準搭載し、デスクトップ端末で日本語・中国語を崩れず表示できます。"
        ]
      },
      {
        id: "installer",
        title: "インストーラー機能",
        bullets: [
          "1 画面 1 質問、中央配置のモノクロ UI。",
          "カーネル選択: linux / linux-zen / linux-lts / linux-cachyos (linux-cachyos-nvidia-open 対応)。",
          "34 種類の DE/WM から複数同時選択可能。",
          "地域 → 都市の 2 ステップタイムゾーン選択。",
          "ネットワーク選択: NetworkManager または省メモリな systemd-networkd + iwd。",
          "ゲームプリセット: [multilib]、gamemode、mangohud、lib32、scx-scheds。",
          "実測 2 MiB ダウンロード速度 (MB/s) でミラーを自動選別。",
          "Windows の領域を保護し、中断時はパーティション表を復元。"
        ]
      },
      {
        id: "optimization",
        title: "省メモリ・最適化・長期保守",
        bullets: [
          "Btrfs zstd:3 + モノクロ Limine に最新 1-2 スナップショット。",
          "zram (最大 8 GiB)、RAM 連動 /tmp 上限、coredumpd 無効化、earlyoom、irqbalance、ananicy-cpp、systemd-oomd。",
          "sysctl: dirty_bytes=256M、compaction_proactiveness=0、split_lock_mitigate=0、TCP BBR + fq。",
          "udev I/O スケジューラ (NVMe=none / SSD=mq-deadline / HDD=bfq)、tracker/baloo 無効化。",
          "/boot 空き容量事前チェックフック、journald 128M、/var/tmp 7 日自動削除、週次・月次保守。"
        ]
      },
      {
        id: "commands",
        title: "主要コマンド",
        commands: [
          ["sudo kyokai-update", "GitHub から設定・フック・タイマーを更新"],
          ["kyokai-ctl status", "Btrfs・/boot・zram・孤立パッケージ・.pacnew 確認"],
          ["sudo kyokai-ctl clean --deep", "キャッシュ・サムネイル・孤立パッケージ整理"],
          ["kyokai-ctl export [file]", "パッケージ一覧を保存"],
          ["sudo kyokai-ctl restore <file>", "保存した一覧から復元"],
          ["sudo kyokai-ctl rank-mirrors", "実測速度で最速 5 ミラーを選択"],
          ["sudo kyokai-ctl limine-sync", "Limine と最新 1-2 スナップショットを再生成"]
        ]
      },
      {
        id: "community",
        title: "リンク",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "ソース・リリース"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["スクリーンショット", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU 画像"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "準備中"]
        ]
      }
    ]
  },
  es: {
    navLabel: "Contenido",
    pill: "KyokaiLinux 1.1.1 · Btrfs zstd:3 · Limine",
    lead: "Fork minimalista de Arch Linux enfocado en poca RAM, juegos fluidos y limpieza durante años. Instalador paso a paso en blanco y negro y actualizaciones desde GitHub.",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "Capturas",
    themeLight: "Claro",
    themeDark: "Oscuro",
    sections: [
      {
        id: "overview",
        title: "Resumen",
        paragraphs: [
          "ISO de ~544 MiB con zstd nivel 22. Incluye wqy-microhei para mostrar caracteres CJK correctamente en el escritorio e instalador en 5 idiomas."
        ]
      },
      {
        id: "installer",
        title: "Instalador",
        bullets: [
          "Una pregunta por pantalla, estilo minimalista blanco y negro.",
          "Kernels: linux, linux-zen, linux-lts y linux-cachyos (con linux-cachyos-nvidia-open).",
          "Selección múltiple de 34 entornos DE/WM.",
          "Zona horaria en 2 pasos: región y ciudad.",
          "Red: NetworkManager o systemd-networkd + iwd (menos RAM).",
          "Preset Gaming opcional: [multilib], gamemode, mangohud, lib32 y scx-scheds.",
          "Ranking de espejos por velocidad real de descarga (MB/s).",
          "Dual-boot seguro con Windows y reversión de particiones al cancelar."
        ]
      },
      {
        id: "optimization",
        title: "Optimización y durabilidad",
        bullets: [
          "Btrfs zstd:3 y Limine monocromo con 1-2 snapshots recientes.",
          "zram (8 GiB máx.), límite /tmp dinámico (1-4 GiB), coredumpd desactivado, earlyoom, irqbalance, ananicy-cpp y systemd-oomd.",
          "sysctl: dirty_bytes=256M, compaction_proactiveness=0, split_lock_mitigate=0, TCP BBR + fq.",
          "Reglas udev de I/O (NVMe none, SSD mq-deadline, HDD bfq) e indexadores tracker/baloo desactivados.",
          "Hook de espacio libre en /boot (< 60 MiB), journald 128M, /var/tmp 7 días y mantenimiento automático."
        ]
      },
      {
        id: "commands",
        title: "Comandos",
        commands: [
          ["sudo kyokai-update", "Actualizar scripts, hooks y reglas desde GitHub"],
          ["kyokai-ctl status", "Estado de Btrfs, /boot, zram, huérfanos y .pacnew"],
          ["sudo kyokai-ctl clean --deep", "Limpieza profunda de caché y huérfanos"],
          ["kyokai-ctl export [archivo]", "Guardar lista de paquetes"],
          ["sudo kyokai-ctl restore <archivo>", "Restaurar paquetes"],
          ["sudo kyokai-ctl rank-mirrors", "Elegir 5 espejos más rápidos"],
          ["sudo kyokai-ctl limine-sync", "Reconstruir Limine con 1-2 snapshots"]
        ]
      },
      {
        id: "community",
        title: "Comunidad",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Código y releases"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Capturas", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Próximamente"]
        ]
      }
    ]
  },
  zh: {
    navLabel: "目录",
    pill: "KyokaiLinux 1.1.1 · Btrfs zstd:3 · Limine",
    lead: "面向低内存占用、游戏响应与长期整洁的极简 Arch Linux 分支。黑白分步安装器、安全的 Windows 双系统以及来自 GitHub 的直接更新。",
    ctaGithub: "GitHub",
    ctaTelegram: "Telegram",
    ctaScreens: "截图",
    themeLight: "浅色",
    themeDark: "深色",
    sections: [
      {
        id: "overview",
        title: "简介",
        paragraphs: [
          "采用 zstd 22 级压缩，ISO 约 544 MiB。内置 wqy-microhei 确保桌面终端正常显示中日韩字符，安装器与手册均支持 5 种语言。"
        ]
      },
      {
        id: "installer",
        title: "安装器功能",
        bullets: [
          "居中黑白界面，每屏一个问题。",
          "内核可选：linux、linux-zen、linux-lts、linux-cachyos（自动配置 [cachyos] 与 linux-cachyos-nvidia-open）。",
          "支持多选 34 种桌面环境或窗口管理器。",
          "两步时区选择：先选地区/大洲，再选城市。",
          "网络栈可选：NetworkManager 或低内存 systemd-networkd + iwd。",
          "可选游戏预设：启用 [multilib]，安装 gamemode、mangohud、lib32 与 scx-scheds。",
          "按 2 MiB 实测下载速度 (MB/s) 对 Arch 镜像排序。",
          "安全 Windows 双系统，取消或出错时自动回滚分区表。"
        ]
      },
      {
        id: "optimization",
        title: "低内存与长期维护",
        bullets: [
          "Btrfs zstd:3 + 黑白 Limine 自动保留最新 1-2 个快照。",
          "zram (最高 8 GiB)、按内存限制 /tmp (1-4 GiB)、禁用 coredumpd、earlyoom、irqbalance、ananicy-cpp、systemd-oomd。",
          "sysctl：dirty_bytes=256M、compaction_proactiveness=0、split_lock_mitigate=0、TCP BBR + fq。",
          "udev I/O 调度（NVMe none / SSD mq-deadline / HDD bfq）并默认禁用 tracker/baloo 索引器。",
          "/boot 剩余空间预检查钩子（< 60 MiB 中止）、journald 128M、/var/tmp 7 天清理与定期维护。"
        ]
      },
      {
        id: "commands",
        title: "常用命令",
        commands: [
          ["sudo kyokai-update", "从 GitHub 同步配置、钩子与定时器"],
          ["kyokai-ctl status", "查看 Btrfs、/boot、zram、孤立包与 .pacnew"],
          ["sudo kyokai-ctl clean --deep", "深度清理缓存、缩略图与孤立包"],
          ["kyokai-ctl export [文件]", "导出已安装包列表"],
          ["sudo kyokai-ctl restore <文件>", "从列表恢复软件包"],
          ["sudo kyokai-ctl rank-mirrors", "按实测速度选出前 5 个镜像"],
          ["sudo kyokai-ctl limine-sync", "重建 Limine 并保留 1-2 个快照"]
        ]
      },
      {
        id: "community",
        title: "社区",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "源码与发行版"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["截图", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU 截图"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "即将上线"]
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
  document.getElementById("theme-icon").textContent =
    theme === "dark" ? data.themeLight : data.themeDark;
}

function render(lang) {
  currentLang = HANDBOOK[lang] ? lang : "en";
  const data = HANDBOOK[currentLang];
  document.documentElement.lang = currentLang;
  localStorage.setItem("kyokai_lang", currentLang);

  document.querySelectorAll(".lang-group button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.lang === currentLang);
  });

  document.getElementById("nav-label").textContent = data.navLabel;
  document.getElementById("hero-pill").textContent = data.pill;
  document.getElementById("hero-lead").textContent = data.lead;
  document.getElementById("cta-github").textContent = data.ctaGithub;
  document.getElementById("cta-telegram").textContent = data.ctaTelegram;
  document.getElementById("cta-screens").textContent = data.ctaScreens;
  document.getElementById("theme-icon").textContent =
    currentTheme === "dark" ? data.themeLight : data.themeDark;

  const toc = document.getElementById("toc");
  const container = document.getElementById("sections");
  toc.innerHTML = "";
  container.innerHTML = "";

  data.sections.forEach((sec) => {
    const a = el("a", "", sec.title);
    a.href = "#" + sec.id;
    toc.appendChild(a);

    const card = el("section", "card");
    card.id = sec.id;
    card.appendChild(el("h2", "", sec.title));

    if (sec.paragraphs) {
      sec.paragraphs.forEach((p) => card.appendChild(el("p", "", p)));
    }
    if (sec.bullets) {
      const ul = el("ul");
      sec.bullets.forEach((b) => ul.appendChild(el("li", "", b)));
      card.appendChild(ul);
    }
    if (sec.commands) {
      const list = el("div", "cmd-list");
      sec.commands.forEach(([cmd, desc]) => {
        const row = el("div", "cmd-item");
        row.appendChild(el("code", "", cmd));
        row.appendChild(el("span", "", desc));
        list.appendChild(row);
      });
      card.appendChild(list);
    }
    if (sec.links) {
      const grid = el("div", "link-grid");
      sec.links.forEach(([name, href, sub]) => {
        const cardLink = el("a", "link-card");
        cardLink.href = href;
        cardLink.target = "_blank";
        cardLink.rel = "noopener";
        cardLink.appendChild(document.createTextNode(name));
        cardLink.appendChild(el("small", "", sub));
        grid.appendChild(cardLink);
      });
      card.appendChild(grid);
    }
    container.appendChild(card);
  });
}

document.querySelectorAll(".lang-group button").forEach((btn) => {
  btn.addEventListener("click", () => render(btn.dataset.lang));
});

document.getElementById("theme-toggle").addEventListener("click", () => {
  applyTheme(currentTheme === "dark" ? "light" : "dark");
});

applyTheme(currentTheme);
render(currentLang);
