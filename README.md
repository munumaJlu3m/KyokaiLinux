```text
   ┌────┬────┐
   │    │    │
 ──┼────◈────┼──
   │    │    │
   └────┴────┘
  Kyōkai [境界]
```

# Kyōkai [境界]

Minimalist Arch Linux fork. Small ISO, Btrfs with `zstd:3`, Limine bootloader, and a simple console installer that won't wreck your Windows partition.

English only in the OS itself. Handbook website (5 languages): https://munumajlu3m.github.io/KyokaiLinux/
Screenshots: [screens.md](screens.md)

## What you get

- **Small live ISO** — netinstall setup with split Wi-Fi/Ethernet firmware and `zstd -19` SquashFS. Packages are pulled fresh during install.
- **Btrfs `zstd:3` only** — `@`, `@home`, `@log`, `@pkg` (and optional `@snapshots`) mounted with `noatime,compress=zstd:3,space_cache=v2,discard=async`.
- **Stays clean for years** — `zram` swap (`zstd`, capped at 8 GiB), `journald` capped at `128M`, automatic `paccache -rk2` pacman hook, weekly cleanup timer, monthly `fstrim`, scrub, and filtered balance. Optional Snapper snapshots with a hard cap (`NUMBER_LIMIT=5`).
- **Limine only** — works on both UEFI and Legacy BIOS. Automatically detects Windows and adds an `efi_chainload` entry for it.
- **Dual-boot and real rollback** — finds unallocated space next to Windows without touching the Windows ESP. Creates its own 512 MiB FAT32 boot partition inside the free gap. Before writing anything (or launching `cfdisk`), it saves a backup of the partition table. Pressing `Esc` or hitting an error restores the original table in reverse order.
- **Audio and GPU out of the box** — PipeWire + WirePlumber + `sof-firmware`. Detects your GPU via `lspci` and preselects AMD, Intel, NVIDIA Open, nouveau, hybrid laptop, or VM drivers.
- **34 environments** — Minimal TTY, KDE, GNOME, COSMIC, Xfce, Cinnamon, MATE, Budgie, LXQt, LXDE, Enlightenment, Deepin, UKUI, Hyprland, Niri, Sway, River, Labwc, Wayfire, Cage, Weston, i3, bspwm, Awesome, Qtile, XMonad, herbstluftwm, Openbox, Fluxbox, IceWM, JWM, FVWM3, pekwm, Window Maker. Filter with `/` or switch categories with `Tab`.
- **First-boot welcome** — prints links to GitHub, Telegram, Discord, and the Handbook the first time you log into a TTY, terminal, or desktop (`kyokai-ctl welcome` brings it back anytime).

## Tools

`kyokai-ctl` is a small Rust binary included on every install:

```bash
kyokai-ctl status
kyokai-ctl clean
kyokai-ctl snapshot-list
kyokai-ctl limine-sync
kyokai-ctl welcome
```

`limine-sync` runs automatically through a pacman hook on kernel, microcode, and Limine updates. It keeps your Windows dual-boot entry intact.

## Try it or build it

Test the installer without touching your disk:

```bash
cd installer
cargo test
cargo run -- --dry-run
cargo run -- --plan
```

Build the hybrid BIOS/UEFI Limine ISO on Arch Linux (needs `rust`, `cargo`, `arch-install-scripts`, `btrfs-progs`, `dosfstools`, `gptfdisk`, `parted`, `limine`, `squashfs-tools`, `libisoburn`, `mkinitcpio`, `mkinitcpio-archiso`):

```bash
sudo bash scripts/build-iso.sh
```

Boot the ISO in QEMU:

```bash
bash scripts/test-iso-qemu.sh out/kyokai-linux-*.iso uefi
bash scripts/test-iso-qemu.sh out/kyokai-linux-*.iso bios
```

Check repo rules (no comments in code/configs, English-only outside `docs/`):

```bash
python3 scripts/verify-rules.py
```

## Layout

- `installer/` — Rust + `ratatui` installer (`kyokai-installer`) and `kyokai-ctl`
- `archiso/` — minimal live ISO config, Limine template, package list
- `system/` — `os-release`, `fastfetch` config & logo, pacman hooks, timers, `sysctl`
- `docs/` — GitHub Pages Handbook (EN, RU, JA, ES, ZH) and QEMU screenshots
- `scripts/` — ISO builder, QEMU runner, rule checker
- `.github/workflows/build-iso.yml` — CI tests and ISO build

## Community

- GitHub: https://github.com/munumaJlu3m/KyokaiLinux
- Telegram: https://t.me/kyokailinux
- Handbook: https://munumajlu3m.github.io/KyokaiLinux/
- Discord: invite link coming soon

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
