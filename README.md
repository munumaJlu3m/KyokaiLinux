<p align="center">
  <img src="docs/assets/banner.jpg" alt="Kyōkai [境界] — KyokaiLinux" width="100%">
</p>

# KyokaiLinux

Minimalist Arch Linux fork. ~678 MiB hybrid BIOS/UEFI ISO, Btrfs `zstd:3`, monochrome Limine, responsive 3-size Braille `fastfetch`, and a step-by-step black-and-white console installer.

- **Handbook** (EN / RU / JA / ES / ZH, pure black monochrome default + light toggle): https://munumajlu3m.github.io/KyokaiLinux/
- **Release `v1.1.2`**: https://github.com/munumaJlu3m/KyokaiLinux/releases/tag/v1.1.2
- **Screenshots**: [screens.md](screens.md)
- **Telegram**: https://t.me/kyokailinux

## English

- **Hybrid ISO (~678 MiB):** `zstd -22` SquashFS, split Wi-Fi/Ethernet firmware, unused locales/docs/man stripped.
- **Step-by-step black-and-white installer:** centered `kyokai install` wizard in 5 languages (English, Русский, 日本語, Español, 中文) with a **two-step GPU picker** (vendor first, then matching drivers with hints), two-step continent → city timezone picker, and `1024 MiB` ESP.
- **Kernels & NVIDIA+LTS safety:** `linux`, `linux-zen`, `linux-lts`, or `linux-cachyos`. When pairing a backup `linux-lts` kernel with NVIDIA Open or Hybrid, the installer selects a single `nvidia-open-dkms` package plus headers for both kernels (no `nvidia-open-dkms` vs `nvidia-open-lts` conflict).
- **Multi-select environments:** pick one or several of 34 DEs/WMs at once (`Space` toggles, `Enter` moves on). Exactly one display manager is enabled.
- **Safe Windows dual-boot & rollback:** `Install alongside Windows`, `Use free space`, `Use partition`, `Erase entire disk`, `cfdisk`. Leaves Windows NTFS, Recovery, and ESP untouched and restores partition table backups on cancel or error.
- **Responsive `fastfetch`:** `small` (`20×10`), `medium` (`26×13`), and `large` (`35×18`) Braille logos picked automatically via `kyokai-fastfetch` / `/etc/profile.d/kyokai-fastfetch.sh` (sourced from `/etc/skel/.bashrc` for GUI terminals too). A custom `~/.config/fastfetch/config.jsonc` takes priority if created.
- **Btrfs `zstd:3`, firewall & privacy:** `@`, `@home`, `@log`, `@pkg`, optional `@snapshots`, Limine RAM rescue shell (`break=premount`), `nftables` with `destroy table inet filter` and `udp sport 67 udp dport 68 accept`, stable MAC defaults (`wifi.cloned-mac-address=stable`, `ethernet.cloned-mac-address=preserve`, `iwd` `AddressRandomization=once`, `systemd.link` `MACAddressPolicy=none` preserving factory/kernel MAC on wired and letting `iwd` handle wireless), and `96-kyokai-os-release.hook` preserving `/usr/lib/os-release`.
- **CLI & maintenance:** `kyokai-clean` enforces root and checks `/usr/bin/flatpak`; `kyokai-doctor` recommends `sudo pacman -Sy archlinux-keyring && sudo pacman -Syu`; `kyokai-boot-repair` clears duplicate `Kyokai` UEFI NVRAM entries before recreating; `kyokai-update` preserves local edits to `nftables.conf`, `30-kyokai-mac-rand.conf`, `iwd/main.conf`, and `earlyoom` as `.kyokainew` and reloads services when changed.

### Commands

| Command | Purpose |
| --- | --- |
| `kyokai-status` | Btrfs flags, `/boot`, zram, orphans, `.pacnew`, failed units, services |
| `kyokai-doctor` | Health check: kernels, `/boot`, OOM, NTP, nftables, UEFI, keyring, Btrfs, SMART |
| `sudo kyokai-clean [--deep]` | Prune cache, logs, >30d Trash/thumbnails, unused flatpaks, and orphans |
| `kyokai-export [file]` | Save native (`-Qqen`) and foreign (`-Qqem`) package lists |
| `sudo kyokai-restore <file>` | Restore package list |
| `sudo kyokai-rollback <num>` | Promote Snapper snapshot to `@` (keeps 2 `@.broken`) |
| `sudo kyokai-boot-repair` | Delete duplicate `Kyokai` UEFI NVRAM entries and rebuild `limine.conf` |
| `kyokai-news` | Check Arch Linux RSS news for manual intervention |
| `sudo kyokai-mirrors` | Rank top 5 Arch mirrors by 2 MiB download speed |
| `sudo kyokai-limine` | Scan kernels + matched snapshots + RAM rescue shell |
| `sudo kyokai-balance` | Smart Btrfs balance only when unallocated < 20% |
| `sudo kyokai-nodatacow <dir>` | Disable CoW (`+C`) for VM images, DBs, or torrents |
| `sudo kyokai-update` | Update configs from GitHub `main` (preserves user-managed files via `.kyokainew`) |
| `kyokai-fastfetch` | Run `fastfetch` with size-matched Braille logo |

### Build & test

```bash
cd installer && cargo test && cargo clippy --all-targets -- -D warnings
python3 scripts/verify-rules.py
sudo bash scripts/build-iso.sh
bash scripts/build-repo.sh
bash scripts/test-iso-qemu.sh out/kyokai-linux-*.iso uefi
```

### Known caveats

- `match_snapshot_kernel` matches snapshots by kernel family (`cachyos`/`lts`/`zen`/`arch`), not exact version string.
- `kyokai-update` downloads raw files from `main` over HTTPS without signature verification (review `.kyokainew` or use `repo/PKGBUILD`).
- `[kyokai]` repo DB (`out/repo/**`) is currently published as a GitHub Actions artifact rather than hosted on GitHub Pages.

---

## Русский

- **Гибридный ISO (~678 МиБ):** SquashFS `zstd -22`, раздельные Wi-Fi/Ethernet прошивки, вырезаны лишние локали, `doc` и `man`.
- **Пошаговый чёрно-белый установщик:** `kyokai install` на 5 языках с **выбором видеокарты в 2 шага** (сначала тип/вендор, затем подходящие драйверы с подсказкой), выбором часового пояса в 2 шага и увеличенным ESP `1024 МиБ`.
- **Ядра и фикс NVIDIA+LTS:** `linux`, `linux-zen`, `linux-lts`, `linux-cachyos`. При выборе запасного `linux-lts` вместе с NVIDIA Open / гибридом ставится один `nvidia-open-dkms` и заголовки обоих ядер (без конфликта с `nvidia-open-lts`).
- **Адаптивный `fastfetch`:** 3 Braille-логотипа (`small` 20×10, `medium` 26×13, `large` 35×18), автоматически подбираются под размер окна через `kyokai-fastfetch` и `/etc/profile.d/kyokai-fastfetch.sh` (подключён в `/etc/skel/.bashrc`, поэтому работает и в GUI-терминалах). Свой `~/.config/fastfetch/config.jsonc` имеет приоритет.
- **Btrfs `zstd:3`, файрвол и приватность:** `nftables` с `destroy table inet filter` и `udp sport 67 udp dport 68 accept`, безопасный MAC (`stable`/`preserve`/`once` и `MACAddressPolicy=none` в `.link`-файлах `systemd-networkd`), хук `96-kyokai-os-release.hook` для сохранения `/usr/lib/os-release`.
- **Фиксы утилит:** `kyokai-clean` проверяет root и `/usr/bin/flatpak`, `kyokai-doctor` советует полное `sudo pacman -Sy archlinux-keyring && sudo pacman -Syu`, `kyokai-boot-repair` чистит дубликаты `Kyokai` в UEFI NVRAM, `kyokai-update` сохраняет пользовательские правки в `.kyokainew` и перезагружает `nftables`/`earlyoom` при изменении.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
