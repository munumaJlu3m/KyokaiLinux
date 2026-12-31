```text
   ┌────┬────┐
   │    │    │
 ──┼────◈────┼──
   │    │    │
   └────┴────┘
  Kyōkai [境界]
```

# KyokaiLinux

Minimalist Arch Linux fork. Small ISO, Btrfs with `zstd:3`, Limine bootloader, and a plain black-and-white console installer that doesn't touch your Windows partition.

Handbook (EN / RU / JA / ES / ZH): https://munumajlu3m.github.io/KyokaiLinux/
Screenshots: [screens.md](screens.md)
Telegram: https://t.me/kyokailinux

## English

### What is inside

- Small live ISO built with `zstd -22` SquashFS, split Wi-Fi/Ethernet firmware, and locales/docs/man stripped.
- Btrfs `zstd:3` only: `@`, `@home`, `@log`, `@pkg` (plus optional `@snapshots`) mounted with `noatime,compress=zstd:3,space_cache=v2,discard=async`.
- Limine bootloader for both UEFI and Legacy BIOS. Automatically detects Windows and adds an `efi_chainload` entry for it.
- Snapper rollback straight from the Limine menu: keeps the latest 1-2 snapshots as boot entries (never more than 2).
- Safe Windows dual-boot: finds unallocated space next to Windows, leaves the Windows ESP alone, creates a separate 512 MiB FAT32 boot partition inside the free gap, and supports `cfdisk`.
- Real cancel rollback: before changing a disk or opening `cfdisk`, saves a partition table backup to `/tmp/kyokai-rollback/`. Pressing `Esc` or hitting an error restores it in reverse order.
- Built-in mirror ranker: tests Arch mirrors before `pacstrap` and puts the top 5 fastest (fastest first) in `mirrorlist`.
- Stays clean and responsive: `zram` (`zstd`, up to 8 GiB), `earlyoom`, `irqbalance`, `ananicy-cpp`, `systemd-oomd` fallback, `journald` capped at `128M`, automatic `paccache -rk2` hook, weekly cleanup, monthly `fstrim`, scrub, and filtered balance, `DefaultTimeoutStopSec=15s`.
- Audio and GPU out of the box: PipeWire + WirePlumber + `sof-firmware`, `lspci` GPU detection (AMD, Intel, NVIDIA Open, nouveau, hybrid laptops, VMs), `wqy-microhei` bundled so `fastfetch` renders `Kyōkai [境界]` cleanly on desktop terminals.
- 34 desktop and window manager options in the installer (filter with `/`, switch categories with `Tab`).
- Minimal centered black-and-white installer in 5 languages (English, Русский, 日本語, Español, 中文). No ASCII art clutter.
- Own pacman repo package (`repo/PKGBUILD` -> `kyokai-core`) so `kyokai-ctl` and configs update via `pacman -Syu`.
- First-boot welcome card on TTY/terminal/desktop with links to GitHub, Telegram, Discord, and the Handbook.

### Commands

```bash
kyokai-ctl status
kyokai-ctl clean
kyokai-ctl rank-mirrors
kyokai-ctl snapshot-list
kyokai-ctl limine-sync
kyokai-ctl welcome
```

### Build and test

```bash
cd installer
cargo test
cargo run -- --dry-run
cargo run -- --plan
```

Build ISO (Arch Linux host):

```bash
sudo bash scripts/build-iso.sh
```

Build custom pacman repo (`out/repo/x86_64`):

```bash
bash scripts/build-repo.sh
```

Boot ISO in QEMU:

```bash
bash scripts/test-iso-qemu.sh out/kyokai-linux-*.iso uefi
bash scripts/test-iso-qemu.sh out/kyokai-linux-*.iso bios
```

Check repo rules:

```bash
python3 scripts/verify-rules.py
```

---

## Русский

### Что внутри

- Небольшой live-ISO: SquashFS со сжатием `zstd -22`, только нужные Wi-Fi/Ethernet прошивки, без лишних локалей, `doc` и `man`.
- Только Btrfs `zstd:3`: сабвольюмы `@`, `@home`, `@log`, `@pkg` (и опционально `@snapshots`) с флагами `noatime,compress=zstd:3,space_cache=v2,discard=async`.
- Загрузчик Limine для UEFI и Legacy BIOS. Сам находит Windows и добавляет пункт загрузки `efi_chainload`.
- Откат прямо из меню Limine: `kyokai-ctl limine-sync` автоматически добавляет последние 1-2 снэпшота Snapper (не больше двух).
- Безопасный дуалбут с Windows: видит неразмеченное место, не трогает Windows ESP, создаёт отдельный `512 MiB` FAT32 boot-раздел в свободном месте. Есть запуск `cfdisk`.
- Нормальный откат при отмене: перед любым изменением диска (и перед `cfdisk`) сохраняет бэкап таблицы разделов в `/tmp/kyokai-rollback/`. При нажатии `Esc` или ошибке восстанавливает таблицу обратно.
- Встроенный подбор зеркал: перед `pacstrap` проверяет зеркала Arch, выбирает 5 самых быстрых и ставит лучшее первым.
- Оптимизация и защита от зависаний: `zram` (`zstd`, до 8 ГБ), `earlyoom`, `irqbalance`, `ananicy-cpp`, `systemd-oomd`, `journald` до `128M`, хук `paccache -rk2`, еженедельная чистка, ежемесячные `fstrim`, `scrub` и `balance`, таймаут остановки служб `15s`.
- Звук и драйверы из коробки: PipeWire + WirePlumber + `sof-firmware`, автоопределение видеокарты через `lspci` (AMD, Intel, NVIDIA Open, nouveau, гибридные ноутбуки, VM), шрифт `wqy-microhei` чтобы в `fastfetch` на десктопе не было квадратиков.
- 34 окружения и WM в установщике (поиск `/`, фильтр категорий `Tab`).
- Минималистичный чёрно-белый установщик строго по центру, без артов, на 5 языках (English, Русский, 日本語, Español, 中文).
- Свой маленький pacman-пакет/репозиторий (`repo/PKGBUILD` -> `kyokai-core`), чтобы `kyokai-ctl` обновлялся через `pacman -Syu`.
- Приветствие при первом входе в TTY, терминал и на рабочий стол со ссылками на GitHub, Telegram, Discord и Handbook.

### Лицензия / License

GPL-3.0-or-later. See [LICENSE](LICENSE).
