<p align="center">
  <img src="docs/assets/banner.jpg" alt="Kyōkai [境界] — KyokaiLinux" width="100%">
</p>

# KyokaiLinux

Arch Linux setup with Btrfs (`zstd:3`), Limine bootloader, and a plain console installer.

- Docs: https://munumajlu3m.github.io/KyokaiLinux/
- Release `v1.1.5`: https://github.com/munumaJlu3m/KyokaiLinux/releases/tag/v1.1.5
- Agent handoff & fresh OS setup: [AGENTS.md](AGENTS.md)
- Screenshots: [screens.md](screens.md)
- Telegram: https://t.me/kyokailinux

## What it includes

- **ISO (~678 MiB):** hybrid BIOS/UEFI Limine image compressed with `zstd -22`.
- **Installer:** 5 languages (EN, RU, JA, ES, ZH, including translated timezone regions and major cities), two-step GPU picker (vendor first, then matching drivers), `1024 MiB` ESP, safe Windows dual-boot, and silent subprocess execution (no output leaking over the TUI).
- **NVIDIA + LTS fix:** selecting backup `linux-lts` together with NVIDIA Open or Hybrid installs one `nvidia-open-dkms` package plus headers for both kernels instead of conflicting with `nvidia-open-lts`.
- **Networking:** choose `NetworkManager` (default, tray/GUI friendly) or `systemd-networkd + iwd` (fewer background daemons). `systemd.link` uses `MACAddressPolicy=none` so factory Ethernet MACs stay intact; NetworkManager uses `stable` for Wi-Fi and `preserve` for Ethernet; `iwd` uses `AddressRandomization=once`.
- **Local Wi-Fi storage (`kyokai-storage`):** optional installer step sharing `/srv/kyokai-storage` (`~/Storage`) on LAN port `8090` for photos, videos, and files (private subnets only in `nftables`). Check status with `kyokai-storage`.
- **Clipboard screenshots (`kyokai-screenshot`):** `Print` (full screen) and `Shift+Print` (area) copy directly to clipboard via `grim`/`slurp`/`wl-copy` (Wayland) or `maim`/`xclip` (X11).
- **Responsive `fastfetch`:** `small`/`medium`/`large` Braille logos loaded from both `/etc/profile.d/` and `~/.bashrc` (user `~/.config/fastfetch/config.jsonc` takes priority).

## Commands

| Command | Purpose |
| --- | --- |
| `kyokai-storage [status\|token]` | Show local Wi-Fi storage status, LAN URL with `?token=`, or access token |
| `sudo kyokai-storage enable\|disable` | Toggle `kyokai-storage.service`, `~/Storage` symlink, and LAN port `8090` rule |
| `kyokai-screenshot [region]` | Capture full screen or selected area to clipboard |
| `kyokai-status` | Btrfs flags, `/boot`, zram, orphans, `.pacnew`, services |
| `kyokai-doctor` | Kernels, `/boot`, OOM, NTP, nftables, UEFI, keyring, Btrfs, SMART |
| `sudo kyokai-clean [--deep]` | Prune cache, logs, old Trash/thumbnails, flatpaks, orphans |
| `sudo kyokai-rollback <num>` | Promote Snapper snapshot to `@` (warns on `/boot` module mismatch) |
| `sudo kyokai-boot-repair` | Remove duplicate `Kyokai` UEFI entries, sync Limine binary, and rebuild `limine.conf` |
| `sudo kyokai-mirrors` | Rank top 5 Arch mirrors by HTTP TTFB ping (ms) |
| `sudo kyokai-update [--check]` | Self-update `kyokai-ctl` + configs from GitHub Releases (SHA-256 verified, preserves local edits in `.kyokainew`) |
| `kyokai-fastfetch` | Run `fastfetch` with user config or adaptive logo |

## Build & test

```bash
cd installer && cargo test && cargo clippy --all-targets -- -D warnings
python3 scripts/verify-rules.py
bash scripts/build-repo.sh
sudo bash scripts/build-iso.sh
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
