const DOCS = {
  ru: {
    navLabel: "Разделы",
    title: "KyokaiLinux",
    lead: "Небольшая сборка на базе Arch Linux с Btrfs (zstd:3), загрузчиком Limine и обычным консольным установщиком.",
    meta: "Версия 1.1.3 · x86_64 · ISO ~678 МиБ · BIOS и UEFI",
    themeLight: "Светлая",
    themeDark: "Тёмная",
    copy: "Копировать",
    copied: "Готово",
    sections: [
      {
        id: "about",
        title: "Что внутри",
        paragraphs: [
          "Это Arch Linux без лишних обёрток. На диске создаются подтома Btrfs @, @home, @log, @pkg и (если нужно) @snapshots со сжатием zstd:3. Загрузочный раздел ESP занимает 1024 МиБ, чтобы спокойно помещались два ядра и initramfs.",
          "Система ставится с локалью en_US.UTF-8 и шрифтом wqy-microhei. Установщик переведён на русский, английский, японский, испанский и китайский, включая названия континентов и основных городов часовых поясов."
        ],
        bullets: [
          "Загрузчик Limine (таймаут 2 сек) с пунктами для снэпшотов и аварийной консолью в RAM (break=premount).",
          "Ядра на выбор: linux, linux-zen, linux-lts или linux-cachyos, плюс опциональное запасное linux-lts.",
          "Выбор одного или сразу нескольких окружений из 34 вариантов (DE и WM). Включается один display manager.",
          "Автоподбор логотипа fastfetch (small, medium, large) под размер окна терминала — работает и в TTY, и в kitty/alacritty/foot/konsole через .bashrc. Свой ~/.config/fastfetch/config.jsonc имеет приоритет.",
          "Хук 96-kyokai-os-release.hook возвращает /usr/lib/os-release после обновления пакета filesystem."
        ]
      },
      {
        id: "network",
        title: "Сеть: NetworkManager или networkd + iwd",
        paragraphs: [
          "В установщике есть два варианта сети. Оба работают и по кабелю, и по Wi-Fi, разница в удобстве и памяти."
        ],
        table: {
          headers: ["Вариант", "Как работает", "Когда брать"],
          rows: [
            ["NetworkManager", "Стандартная служба с апплетом в трее, nmtui и nmcli. Сама запоминает сети, VPN (WireGuard/OpenVPN), прокси и модемы.", "Для большинства ПК и ноутбуков. Разница по памяти небольшая (~20–30 МБ)."],
            ["systemd-networkd + iwd", "Сеть поднимается встроенным systemd-networkd, а Wi-Fi — лёгким iwd (настройка через iwctl). Нет фонового демона с DBus-прослойкой и апплетов.", "Если важен минимум RAM и нужен простой конфиг без GUI-утилит."]
          ]
        },
        note: {
          title: "MAC-адреса",
          body: "В NetworkManager для Wi-Fi включены wifi.scan-rand-mac-address=yes и wifi.cloned-mac-address=stable, для Ethernet — preserve. В iwd стоит AddressRandomization=once. В systemd-networkd создаются .link-файлы с MACAddressPolicy=none, чтобы не ломать привязку к заводскому MAC у провайдера и Wake-on-LAN."
        }
      },
      {
        id: "gpu",
        title: "Видеодрайверы",
        paragraphs: [
          "Установщик сначала спрашивает производителя видеокарты, потом показывает подходящие драйверы с короткой подсказкой. Если вместе с запасным linux-lts выбран NVIDIA Open или гибрид, ставится один пакет nvidia-open-dkms и headers обоих ядер — конфликта с nvidia-open-lts нет."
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
          "При установке можно включить простое веб-хранилище для фото, видео и файлов в домашней Wi-Fi сети. Папка лежит в /srv/kyokai-storage (в домашнем каталоге есть ссылка ~/Storage), веб-интерфейс слушает порт 8090."
        ],
        bullets: [
          "Файлы можно кидать прямо в ~/Storage или загружать с телефона через браузер.",
          "Картинки и видео открываются прямо на странице, поддерживается перемотка видео (HTTP Range).",
          "Порт 8090 открывается в nftables только для локальных подсетей (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16).",
          "Состояние и адрес для телефона: kyokai-storage. Включить/выключить позже: sudo kyokai-storage enable | disable."
        ]
      },
      {
        id: "screenshots",
        title: "Скриншоты",
        paragraphs: [
          "Для графических сессий ставятся grim, slurp и wl-clipboard (на Wayland) или maim и xclip (на X11). Скриншот сразу копируется в буфер обмена — можно вставлять через Ctrl+V."
        ],
        table: {
          headers: ["Клавиши / команда", "Действие"],
          rows: [
            ["Print (kyokai-screenshot full)", "Снимок всего экрана в буфер обмена."],
            ["Shift + Print (kyokai-screenshot region)", "Выбор области мышью и копирование в буфер."]
          ]
        },
        note: {
          title: "Готовые хоткеи",
          body: "Для labwc конфиг ~/.config/labwc/rc.xml прописывается сразу при установке. Для sway, hyprland и i3 кладутся готовые фрагменты конфига."
        }
      },
      {
        id: "commands",
        title: "Команды",
        table: {
          headers: ["Команда", "Что делает"],
          rows: [
            ["kyokai-storage [status]", "Статус локального хранилища, путь ~/Storage, число файлов и адрес в сети."],
            ["sudo kyokai-storage enable|disable", "Включить или выключить хранилище и правило nftables для порта 8090."],
            ["kyokai-screenshot [region]", "Скриншот экрана или области в буфер обмена."],
            ["kyokai-doctor", "Проверка ядер, /boot, OOM, NTP, nftables, UEFI, keyring, ошибок Btrfs и SMART."],
            ["kyokai-status", "Параметры монтирования Btrfs, место на /boot, zram, сироты, .pacnew и службы."],
            ["sudo kyokai-clean [--deep]", "Чистка кэша пакетов, логов, корзины/миниатюр старше 30 дней, flatpak и сирот."],
            ["sudo kyokai-rollback <num>", "Откат на снэпшот Snapper (старый @ сохраняется как @.broken)."],
            ["sudo kyokai-boot-repair", "Удаляет дубликаты Kyokai в UEFI NVRAM, создаёт запись заново и обновляет limine.conf."],
            ["sudo kyokai-mirrors", "Тестирует скорость зеркал Arch и записывает топ-5."],
            ["sudo kyokai-update", "Обновляет конфиги с GitHub; локальные правки в nftables/MAC/iwd/earlyoom не трогает (.kyokainew)."],
            ["kyokai-fastfetch", "Запуск fastfetch (берёт ~/.config/fastfetch/config.jsonc, иначе подбирает размер логотипа)."]
          ]
        }
      },
      {
        id: "qemu",
        title: "Проверка в QEMU",
        codeBlocks: [
          {
            label: "Создать диск",
            code: "qemu-img create -f qcow2 kyokai-test.qcow2 32G\ncp /usr/share/edk2/x64/OVMF_VARS.4m.fd ./OVMF_VARS.fd"
          },
          {
            label: "Запустить установщик (UEFI)",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=./OVMF_VARS.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -cdrom kyokai-linux-*-x86_64.iso -boot d \\\n  -device virtio-vga-gl -display gtk,gl=on \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          },
          {
            label: "Запустить установленную систему",
            code: "qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \\\n  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \\\n  -drive if=pflash,format=raw,file=./OVMF_VARS.fd \\\n  -drive file=kyokai-test.qcow2,format=qcow2,if=virtio \\\n  -device virtio-vga-gl -display gtk,gl=on \\\n  -netdev user,id=net0 -device virtio-net-pci,netdev=net0"
          }
        ]
      },
      {
        id: "limits",
        title: "Ограничения",
        bullets: [
          "match_snapshot_kernel подбирает ядро для снэпшота по семейству (cachyos, lts, zen, arch), а не по точной версии. После обновления ядра старый снэпшот может открыться в TTY до sudo kyokai-rollback <num>.",
          "kyokai-update качает файлы с ветки main по HTTPS без проверки подписи. Пользовательские файлы сохраняются рядом как .kyokainew.",
          "Пакетный репозиторий [kyokai] (out/repo/**) сейчас выгружается только в артефакт GitHub Actions, на Pages лежит только документация."
        ]
      }
    ]
  },
  en: {
    navLabel: "Sections",
    title: "KyokaiLinux",
    lead: "Small Arch Linux setup with Btrfs (zstd:3), Limine, and a plain console installer.",
    meta: "Version 1.1.3 · x86_64 · ISO ~678 MiB · BIOS and UEFI",
    themeLight: "Light",
    themeDark: "Dark",
    copy: "Copy",
    copied: "Copied",
    sections: [
      {
        id: "about",
        title: "Overview",
        paragraphs: [
          "KyokaiLinux is Arch Linux with sane defaults baked in. It creates Btrfs subvolumes @, @home, @log, @pkg, and optional @snapshots with zstd:3 compression, plus a 1024 MiB EFI partition so two kernels fit without running out of space.",
          "The installed system uses en_US.UTF-8 with wqy-microhei included. The installer supports English, Russian, Japanese, Spanish, and Chinese, including translated timezone regions and major cities."
        ],
        bullets: [
          "Limine bootloader (2s timeout) with snapshot entries and an in-RAM rescue shell (break=premount).",
          "Kernels: linux, linux-zen, linux-lts, or linux-cachyos, with optional backup linux-lts.",
          "34 desktop environments and window managers; only one display manager is enabled.",
          "Responsive fastfetch (small, medium, large Braille logo) loaded from both /etc/profile.d/ and ~/.bashrc. Custom ~/.config/fastfetch/config.jsonc takes priority.",
          "96-kyokai-os-release.hook restores /usr/lib/os-release after filesystem package upgrades."
        ]
      },
      {
        id: "network",
        title: "Network: NetworkManager vs networkd + iwd",
        table: {
          headers: ["Option", "How it works", "When to pick it"],
          rows: [
            ["NetworkManager", "Standard daemon with tray applets, nmtui, and nmcli. Handles VPNs, proxies, and hot-plugging easily.", "Most desktops and laptops."],
            ["systemd-networkd + iwd", "DHCP/links handled by systemd-networkd, Wi-Fi handled by iwd (iwctl). Fewer background daemons.", "Low-RAM systems or people who prefer plain text configs."]
          ]
        },
        note: {
          title: "MAC addresses",
          body: "NetworkManager uses wifi.scan-rand-mac-address=yes, wifi.cloned-mac-address=stable, and ethernet.cloned-mac-address=preserve. iwd uses AddressRandomization=once. systemd.link sets MACAddressPolicy=none on wired and wireless so factory Ethernet MACs stay intact."
        }
      },
      {
        id: "gpu",
        title: "GPU drivers",
        paragraphs: [
          "The installer asks for the GPU vendor first, then shows matching drivers. With backup linux-lts + NVIDIA Open or Hybrid, it installs one nvidia-open-dkms package plus headers for both kernels so pacman does not hit an nvidia-open-lts conflict."
        ],
        table: {
          headers: ["Option", "Hardware", "Packages"],
          rows: [
            ["AMD Radeon", "All AMD GPUs and APUs.", "mesa, vulkan-radeon, xf86-video-amdgpu"],
            ["Intel Modern", "Broadwell (2015+), UHD, Iris Xe, Arc.", "mesa, vulkan-intel, intel-media-driver"],
            ["Intel Legacy", "Older Intel Gen4–Gen7.", "mesa, vulkan-intel, libva-intel-driver"],
            ["NVIDIA Open", "RTX 20/30/40/50 and GTX 16.", "nvidia-open* / nvidia-open-dkms, nvidia-utils, nvidia-settings, libva-nvidia-driver"],
            ["NVIDIA Nouveau", "Older GTX 700/900/1000 or open-source driver.", "mesa, vulkan-nouveau, xf86-video-nouveau"],
            ["Hybrid", "Intel/AMD iGPU + NVIDIA dGPU laptops.", "iGPU stack + NVIDIA Open"],
            ["VM", "QEMU/VirtIO, VMware, VirtualBox.", "mesa, vulkan-swrast + guest tools"]
          ]
        }
      },
      {
        id: "storage",
        title: "Local Wi-Fi storage (kyokai-storage)",
        paragraphs: [
          "Optional built-in web file share for photos, videos, and files on your home LAN. Files live in /srv/kyokai-storage (symlinked to ~/Storage) and are served on port 8090."
        ],
        bullets: [
          "Drop files into ~/Storage or upload from a phone browser over Wi-Fi.",
          "Inline image previews and video playback with HTTP Range seeking.",
          "Firewall rule only allows private LAN subnets (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16).",
          "Check status and LAN URL with kyokai-storage; toggle later with sudo kyokai-storage enable | disable."
        ]
      },
      {
        id: "screenshots",
        title: "Screenshots",
        paragraphs: [
          "GUI installs include grim, slurp, and wl-clipboard on Wayland, or maim and xclip on X11. Captures go straight to the clipboard."
        ],
        table: {
          headers: ["Shortcut / command", "Action"],
          rows: [
            ["Print (kyokai-screenshot full)", "Copy full screen to clipboard."],
            ["Shift + Print (kyokai-screenshot region)", "Select an area and copy to clipboard."]
          ]
        }
      },
      {
        id: "commands",
        title: "Commands",
        table: {
          headers: ["Command", "Purpose"],
          rows: [
            ["kyokai-storage [status]", "Show service state, ~/Storage path, file count, and LAN URL."],
            ["sudo kyokai-storage enable|disable", "Toggle service and LAN nftables rule for port 8090."],
            ["kyokai-screenshot [region]", "Capture full screen or area to clipboard."],
            ["kyokai-doctor", "Check kernels, /boot, OOM, NTP, nftables, UEFI, keyring, Btrfs, SMART."],
            ["kyokai-status", "Show Btrfs flags, /boot free space, zram, orphans, .pacnew, and services."],
            ["sudo kyokai-clean [--deep]", "Clean package cache, journal, old Trash/thumbnails, unused flatpaks, orphans."],
            ["sudo kyokai-rollback <num>", "Promote Snapper snapshot #num to @."],
            ["sudo kyokai-boot-repair", "Remove duplicate Kyokai UEFI entries, recreate entry, rebuild limine.conf."],
            ["sudo kyokai-mirrors", "Benchmark Arch mirrors and keep the top 5."],
            ["sudo kyokai-update", "Pull configs from GitHub main; keeps user edits as .kyokainew."],
            ["kyokai-fastfetch", "Run fastfetch with ~/.config/fastfetch/config.jsonc or adaptive logo."]
          ]
        }
      },
      {
        id: "limits",
        title: "Known limits",
        bullets: [
          "match_snapshot_kernel matches by kernel family rather than exact version string.",
          "kyokai-update fetches raw files over HTTPS from main without signature verification.",
          "The [kyokai] pacman repo (out/repo/**) is currently only uploaded as a GitHub Actions artifact."
        ]
      }
    ]
  },
  ja: {
    navLabel: "目次",
    title: "KyokaiLinux",
    lead: "Btrfs (zstd:3)・Limine・シンプルなコンソールインストーラーを備えた軽量 Arch Linux 構成。",
    meta: "1.1.3 · x86_64 · ISO ~678 MiB · BIOS / UEFI",
    themeLight: "ライト",
    themeDark: "ダーク",
    copy: "コピー",
    copied: "完了",
    sections: [
      {
        id: "about",
        title: "概要",
        bullets: [
          "ESP は 1024 MiB。2 カーネル + initramfs を余裕をもって格納できます。",
          "GPU はベンダー → ドライバの 2 段階選択。backup linux-lts + NVIDIA Open 時は nvidia-open-dkms を 1 つだけ導入します。",
          "fastfetch は .bashrc と /etc/profile.d から読み込まれ、端末サイズに合わせて small/medium/large を自動選択します。",
          "kyokai-storage で ~/Storage を LAN (:8090) に公開でき、Print / Shift+Print でクリップボードへスクリーンショットを保存できます。"
        ]
      }
    ]
  },
  es: {
    navLabel: "Secciones",
    title: "KyokaiLinux",
    lead: "Configuración ligera de Arch Linux con Btrfs (zstd:3), Limine e instalador en consola.",
    meta: "1.1.3 · x86_64 · ISO ~678 MiB · BIOS / UEFI",
    themeLight: "Claro",
    themeDark: "Oscuro",
    copy: "Copiar",
    copied: "Listo",
    sections: [
      {
        id: "about",
        title: "Resumen",
        bullets: [
          "ESP de 1024 MiB, selección de GPU en dos pasos y fix de nvidia-open-dkms con linux-lts.",
          "fastfetch adaptable cargado también desde ~/.bashrc (respetando ~/.config/fastfetch/config.jsonc).",
          "kyokai-storage comparte ~/Storage en la red local (:8090) y Print / Shift+Print copian capturas al portapapeles."
        ]
      }
    ]
  },
  zh: {
    navLabel: "目录",
    title: "KyokaiLinux",
    lead: "基于 Arch Linux 的轻量配置，使用 Btrfs (zstd:3)、Limine 和简洁控制台安装器。",
    meta: "1.1.3 · x86_64 · ISO ~678 MiB · BIOS / UEFI",
    themeLight: "浅色",
    themeDark: "深色",
    copy: "复制",
    copied: "已复制",
    sections: [
      {
        id: "about",
        title: "概述",
        bullets: [
          "ESP 1024 MiB，两步选择显卡驱动，修复备用 linux-lts + nvidia-open-dkms 冲突。",
          "fastfetch 已在 ~/.bashrc 中引入，GUI 终端也可自适应三档尺寸，并优先读取用户配置。",
          "可选 kyokai-storage 将 ~/Storage 共享到局域网 (:8090)；Print / Shift+Print 截图直接进剪贴板。"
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

let currentLang = localStorage.getItem("kyokai_lang") || "ru";
if (!DOCS[currentLang]) currentLang = "ru";
let currentTheme = localStorage.getItem("kyokai_theme") || "dark";
if (currentTheme !== "light" && currentTheme !== "dark") currentTheme = "dark";

function applyTheme(theme) {
  currentTheme = theme;
  document.documentElement.dataset.theme = theme;
  localStorage.setItem("kyokai_theme", theme);
  const data = DOCS[currentLang] || DOCS.ru;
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
}

document.querySelectorAll(".lang-switch button").forEach((btn) => {
  btn.addEventListener("click", () => render(btn.dataset.lang));
});

document.getElementById("theme-toggle").addEventListener("click", () => {
  applyTheme(currentTheme === "dark" ? "light" : "dark");
});

applyTheme(currentTheme);
render(currentLang);
