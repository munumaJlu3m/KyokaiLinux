# Kyōkai [境界] — Screenshots

All captures were taken directly from QEMU (`1280×800`, UEFI and Legacy BIOS) running the hybrid Limine ISO with a test 40 GiB GPT disk containing Windows ESP, MSR, NTFS, Recovery, and 37.1 GiB of unallocated space.

> Note on fonts: Limine's built-in bitmap font and Linux's plain `fbcon` console font only carry 256–512 glyphs, so the kanji in `Kyōkai [境界]` show as boxes inside the raw text console. On installed desktop sessions, `wqy-microhei` is installed automatically so `Kyōkai [境界]` renders properly in terminals and `fastfetch`.

## Limine Boot Menu (Legacy BIOS)

![Limine BIOS boot menu](docs/screenshots/01-limine-bios.png)

## Limine Boot Menu (UEFI)

![Limine UEFI boot menu](docs/screenshots/02-limine-uefi.png)

## First-Boot Welcome Card (TTY)

![First-boot welcome](docs/screenshots/03-first-boot-welcome.png)

## Fastfetch

![Fastfetch output](docs/screenshots/04-fastfetch.png)

## Installer — Welcome & Hardware Probe

![Installer welcome screen](docs/screenshots/05-installer-welcome.png)

## Installer — Disk & Windows Dual-Boot Detection

![Installer target selection](docs/screenshots/06-installer-target.png)

## Installer — Kernel Choice

![Installer kernel selection](docs/screenshots/07-installer-kernel.png)

## Installer — Graphics Drivers

![Installer GPU selection](docs/screenshots/08-installer-gpu.png)

## Installer — Desktop & Window Manager Catalog (34 options)

![Installer desktop catalog](docs/screenshots/09-installer-desktop.png)

## Installer — Identity, Timezone & Snapper

![Installer system settings](docs/screenshots/10-installer-system.png)

## Installer — Staged Execution Plan (Zero Writes Yet)

![Installer summary screen](docs/screenshots/11-installer-summary.png)
