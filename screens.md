# KyokaiLinux — Screenshots

All captures were taken in QEMU (`1280×800`, UEFI and Legacy BIOS) with a 40 GiB GPT disk simulating Windows (ESP + MSR + NTFS + Recovery + 37.1 GiB unallocated space).

> Font note: plain Linux `fbcon` and Limine's built-in bitmap font only cover Latin/Cyrillic (`latarcyrheb-sun16`), so `日本語`/`中文` in the raw TTY language picker fall back cleanly to `Japanese (JA)` / `Chinese (ZH)` while desktop terminals render full CJK (including `Kyōkai [境界]` in `fastfetch`) via bundled `wqy-microhei`.

## Limine Boot Menu (Legacy BIOS)

![Limine BIOS](docs/screenshots/01-limine-bios.png)

## Limine Boot Menu (UEFI)

![Limine UEFI](docs/screenshots/02-limine-uefi.png)

## First-Boot Welcome (TTY)

![First-boot welcome](docs/screenshots/03-welcome.png)

## Fastfetch

![Fastfetch](docs/screenshots/04-fastfetch.png)

## Installer — Language

![Installer language](docs/screenshots/05-language.png)

## Installer — Disk & Windows Dual-Boot

![Installer disk](docs/screenshots/06-disk.png)

## Installer — Kernel

![Installer kernel](docs/screenshots/07-kernel.png)

## Installer — Graphics

![Installer graphics](docs/screenshots/08-gpu.png)

## Installer — Environment (34 options)

![Installer environment](docs/screenshots/09-desktop.png)

## Installer — Account & Snapper

![Installer account](docs/screenshots/10-account.png)

## Installer — Confirm Plan

![Installer confirm](docs/screenshots/11-confirm.png)

