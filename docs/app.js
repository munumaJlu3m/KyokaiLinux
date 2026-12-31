const HANDBOOK = {
  en: {
    navLabel: "Contents",
    pill: "Arch Linux · Btrfs zstd:3 · Limine",
    lead: "A clean Arch Linux fork built to stay small and uncluttered over years. Plain black-and-white installer, safe Windows dual-boot, automatic updates from GitHub.",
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
          "KyokaiLinux is Arch Linux stripped down to sensible defaults. The live ISO stays around 544 MiB with zstd level 22 compression, split network firmware, and no GUI bloat.",
          "Everything in the OS runs on English (en_US.UTF-8) with wqy-microhei included so desktop terminals render CJK glyphs cleanly. The installer itself supports five languages."
        ]
      },
      {
        id: "installer",
        title: "Step-by-step installer",
        bullets: [
          "One question per screen inside a centered black-and-white dialog.",
          "Pick one or multiple desktop environments and window managers at the same time (Space toggles, Enter continues).",
          "Built-in mirror ranker checks Arch mirrors and lets you install from the fastest one.",
          "Windows NTFS, Recovery, and ESP partitions are detected automatically and left untouched in dual-boot mode.",
          "Before touching any disk (or launching cfdisk), the partition table is backed up to /tmp/kyokai-rollback/. Cancelling restores it in reverse order."
        ]
      },
      {
        id: "updates",
        title: "Updating without reinstalling",
        paragraphs: [
          "You do not need a new ISO to update KyokaiLinux tools or configs. Run kyokai-update to pull the latest scripts, hooks, timers, fastfetch setup, and kyokai-ctl straight from GitHub.",
          "There is also a pacman repository definition (repo/PKGBUILD -> kyokai-core) that builds automatically in GitHub Actions."
        ],
        commands: [
          ["kyokai-update", "Update kyokai-ctl and custom configs from GitHub"],
          ["kyokai-ctl status", "Check Btrfs flags, zram, timers, and daemons"],
          ["kyokai-ctl clean", "Prune pacman cache, logs, and check orphans"],
          ["kyokai-ctl rank-mirrors", "Pick top 5 fastest Arch mirrors"],
          ["kyokai-ctl limine-sync", "Rebuild /boot/limine.conf with 1-2 snapshots"],
          ["kyokai-ctl welcome", "Show community links again"]
        ]
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 & stability",
        bullets: [
          "Subvolumes: @, @home, @log, @pkg, and optional @snapshots with noatime,compress=zstd:3,space_cache=v2,discard=async.",
          "Memory & responsiveness: zram swap (zstd, capped at 8 GiB), earlyoom, irqbalance, ananicy-cpp, and systemd-oomd fallback.",
          "Automatic upkeep: journald capped at 128M, paccache -rk2 hook, weekly cleanup, monthly fstrim, scrub, and filtered balance, DefaultTimeoutStopSec=15s.",
          "Snapshots in Limine: up to 2 newest Snapper snapshots appear automatically in the monochrome Limine boot menu."
        ]
      },
      {
        id: "community",
        title: "Community",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Source code, issues, and CI builds"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Screenshots", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU BIOS, UEFI, and installer captures"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Invite link coming soon"]
        ]
      }
    ]
  },
  ru: {
    navLabel: "Содержание",
    pill: "Arch Linux · Btrfs zstd:3 · Limine",
    lead: "Минималистичный форк Arch Linux, который не засоряется годами. Простой чёрно-белый установщик, безопасный дуалбут с Windows и обновления прямо с GitHub.",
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
          "KyokaiLinux — это чистый Arch Linux с готовыми базовыми настройками. Live-ISO весит около 544 МБ благодаря сжатию zstd -22, раздельным Wi-Fi/Ethernet прошивкам и удалению лишних локалей и доков.",
          "Сама система работает на английском (en_US.UTF-8), но шрифт wqy-microhei встроен сразу, чтобы на десктопе не было квадратиков. Установщик переведён на 5 языков."
        ]
      },
      {
        id: "installer",
        title: "Пошаговый установщик",
        bullets: [
          "Один вопрос на экран, строго по центру в чёрно-белом стиле, без лишних артов и подсказок.",
          "Можно выбрать сразу несколько окружений и WM (Пробел отмечает, Enter идёт дальше).",
          "Встроенный подбор зеркал сам ищет самые быстрые зеркала Arch и даёт выбрать лучшее.",
          "Windows NTFS, Recovery и ESP находятся автоматически и не трогаются при установке в свободное место.",
          "Перед изменением диска или запуском cfdisk делается бэкап таблицы разделов в /tmp/kyokai-rollback/. При отмене всё откатывается обратно."
        ]
      },
      {
        id: "updates",
        title: "Обновление без переустановки",
        paragraphs: [
          "Переустанавливать ISO ради новых скриптов и настроек не нужно. Команда kyokai-update подтягивает свежие версии kyokai-ctl, конфигов, хуков и таймеров прямо с GitHub (VPS не требуется).",
          "Также есть сборка собственного pacman-пакета kyokai-core через GitHub Actions."
        ],
        commands: [
          ["kyokai-update", "Обновить kyokai-ctl и кастомные конфиги с GitHub"],
          ["kyokai-ctl status", "Проверить Btrfs, zram, таймеры и службы"],
          ["kyokai-ctl clean", "Почистить кэш pacman, логи и проверить сирот"],
          ["kyokai-ctl rank-mirrors", "Выбрать топ-5 самых быстрых зеркал Arch"],
          ["kyokai-ctl limine-sync", "Пересобрать /boot/limine.conf + 1-2 снэпшота"],
          ["kyokai-ctl welcome", "Показать ссылки и приветствие заново"]
        ]
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 и плавная работа",
        bullets: [
          "Сабвольюмы: @, @home, @log, @pkg и опционально @snapshots с noatime,compress=zstd:3,space_cache=v2,discard=async.",
          "Анти-фриз: zram (zstd, до 8 ГБ), earlyoom, irqbalance, ananicy-cpp и systemd-oomd.",
          "Чистота: лимит journald 128M, хук paccache -rk2, еженедельная чистка, ежемесячные fstrim, scrub и balance, DefaultTimeoutStopSec=15s.",
          "Откат в Limine: последние 1-2 снэпшота Snapper сами добавляются в чёрно-белое меню загрузчика."
        ]
      },
      {
        id: "community",
        title: "Сообщество",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Исходники, issues и сборки CI"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Скриншоты", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "Снимки из QEMU"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Ссылка скоро появится"]
        ]
      }
    ]
  },
  ja: {
    navLabel: "目次",
    pill: "Arch Linux · Btrfs zstd:3 · Limine",
    lead: "長く使っても散らからない軽量 Arch Linux フォーク。モノクロのシンプルなインストーラー、安全な Windows デュアルブート、GitHub 経由の更新機能を備えています。",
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
          "KyokaiLinux は不要な要素を削ぎ落とした Arch Linux です。zstd レベル 22 で圧縮し、ライブ ISO を約 544 MiB に抑えています。",
          "OS 自体は en_US.UTF-8 ですが wqy-microhei を同梱しているため、デスクトップ環境では日本語・中国語文字も崩れず表示できます。"
        ]
      },
      {
        id: "installer",
        title: "ステップ式インストーラー",
        bullets: [
          "中央のモノクロウィンドウで 1 画面 1 質問ずつ進みます。",
          "複数のデスクトップ環境や WM を同時に選択可能 (Space で選択、Enter で次へ)。",
          "内蔵ミラー計測機能で最速の Arch ミラーを自動で並べ替えます。",
          "Windows の領域を自動検出し、空き領域モードでは Windows を一切変更しません。",
          "変更前や cfdisk 起動前にパーティション表を /tmp/kyokai-rollback/ に保存し、中断時は元に戻します。"
        ]
      },
      {
        id: "updates",
        title: "再インストール不要の更新",
        paragraphs: [
          "VPS は不要です。kyokai-update で最新のスクリプトや設定、kyokai-ctl を GitHub から直接取得して更新できます。"
        ],
        commands: [
          ["kyokai-update", "GitHub からツールと設定を更新"],
          ["kyokai-ctl status", "Btrfs・zram・タイマー・サービス確認"],
          ["kyokai-ctl clean", "キャッシュとログを整理"],
          ["kyokai-ctl rank-mirrors", "最速 5 ミラーを選択"],
          ["kyokai-ctl limine-sync", "Limine と最新 1-2 スナップショットを再生成"]
        ]
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 と最適化",
        bullets: [
          "サブボリューム: @、@home、@log、@pkg、任意の @snapshots。",
          "フリーズ対策: zram (zstd、最大 8 GiB)、earlyoom、irqbalance、ananicy-cpp、systemd-oomd。",
          "自動整理: journald 128M 上限、paccache -rk2 フック、週次・月次メンテナンス。",
          "Limine 起動メニューに最新 1-2 件の Snapper スナップショットを自動追加。"
        ]
      },
      {
        id: "community",
        title: "リンク",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "ソースと CI"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["スクリーンショット", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU 画像"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "準備中"]
        ]
      }
    ]
  },
  es: {
    navLabel: "Contenido",
    pill: "Arch Linux · Btrfs zstd:3 · Limine",
    lead: "Un fork minimalista de Arch Linux pensado para seguir limpio durante años. Instalador en blanco y negro paso a paso, dual-boot seguro y actualizaciones desde GitHub.",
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
          "KyokaiLinux es Arch Linux con valores por defecto sensatos. La ISO ronda los 544 MiB gracias a zstd nivel 22 y limpieza de locales y docs innecesarios.",
          "El sistema usa en_US.UTF-8 e incluye wqy-microhei para mostrar caracteres CJK sin cuadros en el escritorio. El instalador está disponible en 5 idiomas."
        ]
      },
      {
        id: "installer",
        title: "Instalador paso a paso",
        bullets: [
          "Una pregunta por pantalla en un cuadro centrado blanco y negro.",
          "Puedes marcar varios entornos de escritorio o WM a la vez (Espacio marca, Enter avanza).",
          "Ranking automático de espejos Arch antes de instalar.",
          "Detecta Windows y deja su partición ESP intacta.",
          "Guarda copia de la tabla de particiones en /tmp/kyokai-rollback/ antes de escribir o abrir cfdisk."
        ]
      },
      {
        id: "updates",
        title: "Actualizar sin reinstalar",
        paragraphs: [
          "Sin VPS: kyokai-update descarga scripts, configuraciones y kyokai-ctl actualizados directamente desde GitHub."
        ],
        commands: [
          ["kyokai-update", "Actualizar kyokai-ctl y configs desde GitHub"],
          ["kyokai-ctl status", "Ver Btrfs, zram, timers y servicios"],
          ["kyokai-ctl clean", "Limpiar caché y logs"],
          ["kyokai-ctl rank-mirrors", "Elegir los 5 espejos más rápidos"],
          ["kyokai-ctl limine-sync", "Reconstruir Limine con 1-2 snapshots"]
        ]
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 y rendimiento",
        bullets: [
          "Subvolúmenes @, @home, @log, @pkg y @snapshots opcional.",
          "Protección contra congelaciones: zram (zstd, 8 GiB), earlyoom, irqbalance, ananicy-cpp y systemd-oomd.",
          "Mantenimiento: journald 128M, paccache -rk2, limpieza semanal y fstrim/scrub/balance mensual.",
          "Hasta 2 snapshots recientes de Snapper aparecen en el menú monocromo de Limine."
        ]
      },
      {
        id: "community",
        title: "Comunidad",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "Código y CI"],
          ["Telegram", "https://t.me/kyokailinux", "t.me/kyokailinux"],
          ["Capturas", "https://github.com/munumaJlu3m/KyokaiLinux/blob/main/screens.md", "QEMU"],
          ["Discord", "https://github.com/munumaJlu3m/KyokaiLinux#community", "Próximamente"]
        ]
      }
    ]
  },
  zh: {
    navLabel: "目录",
    pill: "Arch Linux · Btrfs zstd:3 · Limine",
    lead: "长期保持干净的极简 Arch Linux 分支。黑白极简分步安装器、安全的 Windows 双系统以及直接来自 GitHub 的更新工具。",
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
          "KyokaiLinux 是去掉冗余的 Arch Linux。使用 zstd 22 级压缩并精简无用文档与语言包后，ISO 体积约 544 MiB。",
          "系统本身为 en_US.UTF-8，并内置 wqy-microhei 以确保桌面终端正常显示中日韩字符。安装器支持 5 种语言。"
        ]
      },
      {
        id: "installer",
        title: "分步安装器",
        bullets: [
          "居中黑白对话框，每屏只问一个问题。",
          "支持同时勾选多个桌面环境或窗口管理器（空格勾选，回车继续）。",
          "内置 Arch 镜像测速并自动挑选最快镜像。",
          "自动识别 Windows 并保持 Windows ESP 不被改动。",
          "写入或运行 cfdisk 前自动备份分区表至 /tmp/kyokai-rollback/，取消时完整回滚。"
        ]
      },
      {
        id: "updates",
        title: "无需重装即可更新",
        paragraphs: [
          "无需自建 VPS：运行 kyokai-update 即可直接从 GitHub 拉取最新的 kyokai-ctl、配置和脚本。"
        ],
        commands: [
          ["kyokai-update", "从 GitHub 更新脚本与配置"],
          ["kyokai-ctl status", "查看 Btrfs、zram 与守护进程"],
          ["kyokai-ctl clean", "清理缓存和日志"],
          ["kyokai-ctl rank-mirrors", "测速并选择前 5 个最快镜像"],
          ["kyokai-ctl limine-sync", "重建 Limine 并加入 1-2 个快照"]
        ]
      },
      {
        id: "btrfs",
        title: "Btrfs zstd:3 与防卡死",
        bullets: [
          "子卷：@、@home、@log、@pkg 及可选 @snapshots。",
          "防卡死组件：zram (zstd, 8 GiB)、earlyoom、irqbalance、ananicy-cpp 与 systemd-oomd。",
          "自动维护：journald 128M、paccache -rk2 钩子、每周清理与每月 fstrim/scrub/balance。",
          "Limine 黑白启动菜单自动包含最新 1-2 个 Snapper 快照。"
        ]
      },
      {
        id: "community",
        title: "社区",
        links: [
          ["GitHub", "https://github.com/munumaJlu3m/KyokaiLinux", "源码与 CI"],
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
