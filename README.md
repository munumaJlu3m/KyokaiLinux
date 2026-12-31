<div align="center">

```text
          ╷           ───┬───           ╷
          │ ╲            │            ╱ │
   ───────┼──┴───────────┼───────────┴──┼───────
          │   ╲          │          ╱   │
   ───────┼────┴───┬─────┼─────┬───┴────┼───────
          │        │     │     │        │
          │   ╭────┴─────┼─────┴────╮   │
    ▄▄▄▄▄ │   │ ▄  ▄     │     ▄  ▄ │   │ ▄▄▄▄▄▄
   █ ▄ ▄ █│ ▄▄█▄▄▄▄▄▄▄   │   ▄▄▄▄▄▄▄█▄▄ │█ ▄  ▄ █
   █ ▀ ▄ █│█ ▄   ▄   █   │   █ ▄ ▄   ▄ █│█    ▀ █
   █▄▄▄▄▄█│█    ▄    █   │   █   ▄     █│█▄▄▄▄▄▄█
  ████████│█▄ ▄   ▄ ▄█   │   █▄ ▄   ▄ ▄█│████████
  ▀▀▀▀▀▀▀▀┴▀▀▀▀▀▀▀▀▀▀▀───┴───▀▀▀▀▀▀▀▀▀▀▀┴▀▀▀▀▀▀▀▀
                 Kyōkai [境界]
```

# Kyōkai [境界]

**A minimalist fork of Arch Linux built to stay lean, fast, and uncluttered for years.**

[![Build Kyōkai ISO](https://github.com/munumaJlu3m/KyokaiLinux/actions/workflows/build-iso.yml/badge.svg)](https://github.com/munumaJlu3m/KyokaiLinux/actions/workflows/build-iso.yml)
![Filesystem](https://img.shields.io/badge/filesystem-Btrfs%20zstd%3A3-6fa388?style=flat-square&labelColor=0a0b10)
![Bootloader](https://img.shields.io/badge/bootloader-Limine-a83b4a?style=flat-square&labelColor=0a0b10)
![Installer](https://img.shields.io/badge/installer-Rust%20%2B%20ratatui-8c9cb8?style=flat-square&labelColor=0a0b10)
![Language](https://img.shields.io/badge/locale-en__US.UTF--8-cfd6e6?style=flat-square&labelColor=0a0b10)
![License](https://img.shields.io/badge/license-GPL--3.0-c29b59?style=flat-square&labelColor=0a0b10)

</div>

---

## Philosophy

Kyōkai [境界] strips Arch Linux down to a clean, predictable core while removing the painful friction of initial setup.

- **Minimalist by default** — English-only (`en_US.UTF-8`), netinstall live medium with split network firmware and level-19 `zstd` SquashFS so the ISO stays small.
- **Built for longevity on Btrfs (`compress=zstd:3`)** — structured subvolumes (`@`, `@home`, `@log`, `@pkg`, optional `@snapshots`), `noatime,space_cache=v2,discard=async`, `zram` swap (`zstd`, capped at 8 GiB), bounded `journald` logs (`128M`), automatic `paccache` pruning hook, weekly cleanup timer, monthly `fstrim`, scrub, and filtered balance timers.
- **Optional Snapper safety net** — toggle `pre`/`post` pacman snapshots directly inside the installer with strict retention limits (`NUMBER_LIMIT=5`) so snapshots never quietly fill your drive.
- **Limine bootloader only** — modern, fast, dark-themed boot manager supporting both UEFI and Legacy BIOS, with automatic Windows UEFI chainloading (`efi_chainload`).
- **Out-of-the-box audio & GPU drivers** — PipeWire + WirePlumber + `sof-firmware` enabled globally, automatic `lspci` GPU detection with selectable AMD, Intel (modern/legacy), NVIDIA Open, nouveau, hybrid laptop, and VM driver stacks.
- **Dark Wired-inspired console aesthetics** — custom Rust + `ratatui` TUI installer featuring animated utility poles, sagging overhead power lines, apartment silhouettes, and matching `fastfetch`, `os-release`, and TTY banners branded strictly as `Kyōkai [境界]`.

---

## Safe Dual-Boot & True Cancel Rollback

Most beginner-friendly installers fail at two things: coexisting safely with Windows and actually undoing disk changes on cancel. Kyōkai [境界] treats both as first-class invariants.

1. **Windows & Unallocated Space Detection**
   - Automatically detects existing Windows NTFS partitions, Microsoft Recovery partitions, and EFI System Partitions (`ESP`).
   - Detects unallocated free-space gaps down to exact sector boundaries via `sfdisk -J`.
   - In **Free Space (Dual-Boot Safe)** mode, Windows partitions and the Windows ESP are **never formatted or overwritten**. Kyōkai [境界] carves its own dedicated `512 MiB` FAT32 boot partition (`KYOKAI_ESP`) plus a Btrfs root inside the unallocated gap, registers a UEFI boot entry, and adds a Limine chainload entry pointing directly to `EFI/Microsoft/Boot/bootmgfw.efi` via `uuid(...)`.
   - Prefer manual control? Launch `cfdisk` straight from the installer — returning automatically re-probes your layout.

2. **Transactional Staging & Atomic LIFO Rollback**
   - Zero bytes are written to disk during configuration. The **Confirm Plan** screen previews every step clearly marked `[SAFE]` or `[DESTRUCTIVE]`.
   - Before touching any drive (including before launching `cfdisk`), the installer writes a partition table backup (`sgdisk --backup` for GPT, `sfdisk --dump` for MBR/legacy) and persists a rollback journal at `/tmp/kyokai-rollback/journal.json`.
   - Pressing `Esc` to cancel mid-install, hitting `Ctrl+C`, encountering an error, or crashing triggers an automatic **LIFO rollback**: syncs, unmounts in reverse order, restores the exact original partition table, reloads kernel partition state (`partprobe` / `udevadm settle`), and cleans temporary directories.
   - If a live session is ever interrupted hard, run `kyokai-installer --recover` (or press `R` on the welcome screen) to replay the saved rollback journal.

---

## Desktop & Window Manager Catalog (34 Environments)

Filter interactively with `/` or cycle categories with `Tab`:

| Category | Included Options |
| --- | --- |
| **Minimal** | Minimal TTY |
| **Desktop Environments** | KDE Plasma, GNOME, COSMIC, Xfce, Cinnamon, MATE, Budgie, LXQt, LXDE, Enlightenment, Deepin, UKUI |
| **Wayland Compositors** | Hyprland, Niri, Sway, River, Labwc, Wayfire, Cage, Weston |
| **X11 Window Managers** | i3-wm, bspwm, AwesomeWM, Qtile, XMonad, herbstluftwm, Openbox, Fluxbox, IceWM, JWM, FVWM3, pekwm, Window Maker |

All package names are verified against official Arch Linux repositories (`core` / `extra`).

---

## Post-Install Control Utility (`kyokai-ctl`)

Kyōkai [境界] ships a compact compiled Rust maintenance binary:

```bash
kyokai-ctl status
kyokai-ctl clean
kyokai-ctl snapshot-list
kyokai-ctl limine-sync
```

`kyokai-limine-sync` runs automatically via a pacman hook whenever kernels, microcode, or Limine update — regenerating `/boot/limine.conf` from `/etc/kyokai/boot.json` without losing your Windows dual-boot entry.

---

## Repository Structure

```text
KyokaiLinux/
├── installer/                 Rust + ratatui console installer & kyokai-ctl binary
├── archiso/                   Minimal live ISO profile, Limine template & package list
├── system/                    Target OS branding, fastfetch art, hooks, timers & sysctl
├── scripts/
│   ├── build-iso.sh           Builds zstd-19 SquashFS & Limine hybrid BIOS+UEFI ISO
│   ├── test-iso-qemu.sh       Boots built ISO in QEMU (UEFI / BIOS)
│   └── verify-rules.py        Automated audit for code hygiene, locale & branding
└── .github/workflows/
    └── build-iso.yml          CI tests + Arch container ISO build & release publishing
```

---

## Building & Testing

### Preview Installer (zero disk writes)

```bash
cd installer
cargo test
cargo run -- --dry-run
cargo run -- --plan
```

### Build the Hybrid Limine ISO (Arch Linux host)

Required packages: `rust`, `cargo`, `arch-install-scripts`, `btrfs-progs`, `dosfstools`, `gptfdisk`, `parted`, `limine`, `squashfs-tools`, `libisoburn`, `mkinitcpio`, `mkinitcpio-archiso`.

```bash
sudo bash scripts/build-iso.sh
```

Output ISO and SHA-256 checksum are written to `out/`.

### Boot in QEMU

```bash
bash scripts/test-iso-qemu.sh out/kyokai-linux-*.iso uefi
bash scripts/test-iso-qemu.sh out/kyokai-linux-*.iso bios
```

### Run Repository Audit

```bash
python3 scripts/verify-rules.py
```

---

## License

Released under the [GNU General Public License v3.0 or later](LICENSE).
