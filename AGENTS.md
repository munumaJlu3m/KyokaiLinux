# KyokaiLinux — Agent Handoff & Dev Setup

This file tells Antigravity (or any coding agent) how to set up a fresh KyokaiLinux / Arch Linux install, understand the project, follow repo rules, and continue development and releases without losing context.

## Current State

- **Repository:** `https://github.com/munumaJlu3m/KyokaiLinux`
- **Docs (GitHub Pages):** `https://munumajlu3m.github.io/KyokaiLinux/`
- **Latest release:** `v1.1.5` (`08442b1`), published with all 7 release assets:
  - `kyokai-linux-2027.01.01-x86_64.iso` (678 MiB, BIOS/UEFI Limine hybrid)
  - `kyokai-linux-2027.01.01-x86_64.iso.sha256`
  - `kyokai-ctl`
  - `kyokai-configs.tar.gz`
  - `kyokai-version.txt`
  - `kyokai-update-manifest.sha256`
  - `kyokai-core-1.1.5-1-x86_64.pkg.tar.zst`
- **GitHub Actions:** `Build KyokaiLinux ISO` runs on pushes to `main` and `v*` tags (runs `cargo test`, `verify-rules.py`, builds ISO, `kyokai-core`, and `kyokai-update` assets; publishes GitHub Release on `v*` tags). `pages-build-deployment` publishes `docs/`.
- **All source code, docs, configs, and release artifacts are pushed to GitHub.** Only gitignored local outputs (`installer/target/`, `out/*.qcow2`, `out/*.fd`, `out/*.iso`) stay local.

## Fresh OS Bootstrap (Arch Linux / KyokaiLinux)

Run on the newly installed OS to restore the complete development, ISO build, and QEMU testing environment:

```bash
sudo pacman -Syu --needed \
  git github-cli base-devel rustup curl tar zstd python python-pillow \
  arch-install-scripts btrfs-progs dosfstools gptfdisk parted limine \
  squashfs-tools libisoburn mkinitcpio mkinitcpio-archiso pacman-contrib \
  qemu-desktop edk2-ovmf

rustup default stable
gh auth login
git clone https://github.com/munumaJlu3m/KyokaiLinux.git ~/Documents/Kyokai
cd ~/Documents/Kyokai
```

If using a minimal headless machine instead of desktop QEMU, replace `qemu-desktop` with `qemu-base`. If `rust` package is used instead of `rustup`, skip `rustup default stable`.

## Installed KyokaiLinux Runtime Notes

- **One-command updates:**
  - `kyokai-update --check` (no root) checks `releases/latest/download/kyokai-version.txt`.
  - `sudo kyokai-update` downloads `kyokai-ctl`, `kyokai-configs.tar.gz`, and `kyokai-update-manifest.sha256`, verifies SHA-256, backs up previous files to `/var/lib/kyokai/backup-*`, replaces `kyokai-ctl` and symlinks, updates unmodified configs tracked in `/var/lib/kyokai/managed-hashes.txt`, and saves upstream changes for user-edited files as `.kyokainew`. Removes legacy `90-kyokai-limine.hook` if present.
- **Multi-kernel switching (Limine):**
  - `99-kyokai-limine.hook` runs strictly after `90-mkinitcpio-install.hook`. The installer also calls `kyokai-ctl limine-sync` explicitly after `mkinitcpio -P`.
  - In Limine (2s timeout, `remember_last_entry: yes`), pick `/KyokaiLinux (linux-cachyos)` or `/KyokaiLinux (linux-lts)`. The recovery entry intentionally prefers `linux-lts`.
  - If upgrading an older install with only `linux-lts` listed, run `sudo kyokai-limine`.
- **LAN storage (`kyokai-storage`):**
  - Protected by token auth (`kyokai-storage token`, `.kyokai-token` `0600`, `HttpOnly; SameSite=Strict` cookie, login form, CSRF `Origin`/`Host`/`Sec-Fetch-Site` checks, SVG/HTML forced `attachment` + `sandbox` CSP).
  - Toggle anytime with `sudo kyokai-storage enable` / `disable` (service unit is always installed; creates `~/Storage -> /srv/kyokai-storage` if absent and rolls back `nftables` on failure).
- **Firewall (`nftables`):**
  - `chain input` is `policy drop` (port `8090` allowed only from RFC1918 subnets when storage is enabled).
  - `chain forward` is `policy drop` with `ct state { established, related } accept`. Add explicit rules in `/etc/nftables.conf` for Docker, Podman, libvirt, Waydroid, SSH, mDNS, or KDE Connect.

## Repository Map

- `installer/src/main.rs` — TUI entry point (`kyokai-installer`), modals, key handling, CLI flags (`--plan`, `--dry-run`, `--recover`, `--version`).
- `installer/src/lib.rs` — Shared constants (`BTRFS_OPTS`, `KYOKAI_ALIASES`, `DEFAULT_MIRRORS`, `NFT_STORAGE_RULE`), `render_limine_conf`, `parse_curl_ping_ms`, `format_latency`, `patch_nftables_storage_rule`.
- `installer/src/model.rs` — Core enums and structs (`FirmwareMode`, `KernelChoice`, `GpuChoice`, `InstallTargetMode`, `InstallConfig`, `SystemProbe`).
- `installer/src/probe.rs` — Disk/GPU/CPU/RAM/Windows/timezone probing.
- `installer/src/disk.rs` — `sgdisk`/Btrfs/FAT32 partitioning and LIFO `RollbackStack` journal.
- `installer/src/catalog.rs` — 34 DE/WM entries, deterministic `resolve_desktop_plan()`, `firmware_packages(gpu)`, `gaming_packages()`, `resolve_gpu_packages()`, `base_packages()`.
- `installer/src/desktop_cfg.rs` — Generators for `labwc`, `Hyprland` (`hyprland.lua` 0.57+), `sway`, `niri`, `i3`, `waybar`, `fuzzel`, `mako`, GTK, locale/xkb/vconsole.
- `installer/src/install.rs` — `run_install()`, tracked `pacstrap`/`pacman` runner, chroot setup, `mkinitcpio`, `greetd` font ordering drop-in, `efibootmgr`/`limine bios-install`.
- `installer/src/mirror.rs` — Parallel HTTP TTFB ping ranking (`ms`).
- `installer/src/state.rs` — Wizard state machine, upfront `CustomPartitioned`/ESP validation, expanded `is_reserved_username()`.
- `installer/src/ui.rs` — Centered monochrome `ratatui` wizard UI.
- `installer/src/i18n.rs` — EN/RU/JA/ES/ZH translations (including clean Russian timezone cities).
- `installer/src/theme.rs` — Monochrome theme styles.
- `installer/src/cfdisk.rs` — Interactive `cfdisk` wrapper.
- `installer/src/storage.rs` + `installer/src/storage_ui.html` — Hardened LAN web storage server and Pinterest-style masonry UI.
- `installer/src/bin/kyokai_ctl.rs` — Multicall CLI (`kyokai-ctl` + 17 symlinks in `/usr/local/bin/`).
- `installer/src/tests.rs` — Installer unit tests (13) + `kyokai_ctl.rs` unit tests (4) = 17 total.
- `system/` — Packaged OS configs, `earlyoom`, `nftables.conf`, `btrfs-ro-overlay` initcpio hook, `fastfetch` profiles/logos, systemd drop-ins/timers, pacman hooks (`80-kyokai-bootspace.hook`, `95-kyokai-paccache.hook`, `96-kyokai-os-release.hook`, `99-kyokai-limine.hook`).
- `archiso/` — Live ISO package list, `pacman.conf`, `limine.conf.in`, `mkinitcpio-live.conf`, `airootfs/`.
- `repo/PKGBUILD` — `kyokai-core` package definition.
- `scripts/` — `verify-rules.py`, `build-repo.sh`, `build-release-assets.sh`, `build-iso.sh`, `build-gaming-kernel.sh`, `test-iso-qemu.sh`.
- `docs/` — GitHub Pages static handbook (`index.html`, `style.css`, `app.js`, `assets/`, `screenshots/`).
- `.github/workflows/` — `build-iso.yml` and `build-gaming-kernel.yml`.

## Strict Repository Rules

Always run `python3 scripts/verify-rules.py` before committing. It enforces:

1. **Zero comments** in code and config files (`.rs`, `.sh`, `.py`, `.toml`, `.yml`, `.yaml`, `.conf`, `.hook`, `.service`, `.timer`, `.jsonc`, `.json`, `.in`, `.x86_64`, `.js`, `.css`, `.html`, `.desktop`, `.rules`, `os-release`, `lsb-release`, `pacman.conf`, `PKGBUILD`). Note: even `https://` inside Rust raw/escaped multiline strings can trip comment regexes; use `concat!(...)` if needed.
2. **No Cyrillic** outside `docs/`, `README.md`, and `installer/src/i18n.rs` (including inside `tests.rs` and `AGENTS.md`).
3. **Strict JSON** in `.json` and `.jsonc` files (no trailing commas or comments).
4. **`NAME="KyokaiLinux"`** must remain in `system/os-release`.

## Build, Test, and Release Workflow

Bump version in `installer/Cargo.toml`, `repo/PKGBUILD`, `README.md`, `docs/index.html`, and `docs/app.js` (note: `kyokai_ctl.rs` reads `env!("CARGO_PKG_VERSION")`).

```bash
python3 scripts/verify-rules.py
cd installer && cargo test && cargo clippy --all-targets -- -D warnings && cargo build --release && cd ..
bash scripts/build-repo.sh && rm -rf repo/pkg repo/src
bash scripts/build-release-assets.sh
sudo bash scripts/build-iso.sh
(cd out && sha256sum -c kyokai-linux-*-x86_64.iso.sha256 && sha256sum -c kyokai-update-manifest.sha256)
```

To publish a release:

```bash
git add -A
git commit -m "KyokaiLinux X.Y.Z: summary"
git tag -a vX.Y.Z -m "KyokaiLinux vX.Y.Z"
git push origin main vX.Y.Z
```

Note: `.github/workflows/build-iso.yml` triggers on `refs/tags/v*` and uploads release files automatically (wait for CI or upload locally built assets with `gh release create vX.Y.Z ...`).

## QEMU Testing Commands

```bash
qemu-img create -f qcow2 out/kyokai-user.qcow2 32G
cp /usr/share/edk2/x64/OVMF_VARS.4m.fd out/OVMF_VARS_user.fd

qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \
  -drive if=pflash,format=raw,file=out/OVMF_VARS_user.fd \
  -drive file=out/kyokai-user.qcow2,format=qcow2,if=virtio \
  -cdrom out/kyokai-linux-*-x86_64.iso -boot d \
  -device virtio-vga-gl -display gtk,gl=on \
  -netdev user,id=net0 -device virtio-net-pci,netdev=net0

qemu-system-x86_64 -machine q35 -enable-kvm -m 4096 -smp 4 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \
  -drive if=pflash,format=raw,file=out/OVMF_VARS_user.fd \
  -drive file=out/kyokai-user.qcow2,format=qcow2,if=virtio \
  -device virtio-vga-gl -display gtk,gl=on \
  -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```

Troubleshooting:
- If QEMU shows `Display output is not active.` even on the ISO, replace `out/OVMF_VARS_user.fd` with a fresh copy of `/usr/share/edk2/x64/OVMF_VARS.4m.fd`.
- If `gl=on` misbehaves on Wayland, use `-device virtio-vga -display gtk`.

## Verified Benchmarks (QEMU, 4 GiB RAM, Btrfs `zstd:3`)

- **Post-audit (`Hyprland + Labwc`, RU, VM, 1 kernel `linux`):** 464 packages, `1.76 GiB` / `1.8G` on `/`. (Down from 500 packages / `3.04 GiB` before firmware/Qt/font trimming.)
- **Idle RAM (pre-trim `v1.1.4` measurements):** `labwc` idle ~`0.4/3.8 GiB` (`11%`), `labwc + foot + fastfetch` `486 MiB`; `Hyprland` idle ~`0.6/3.8 GiB` (`15%`), `Hyprland + foot + fastfetch` `646 MiB`.
- **ISO size:** `678 MiB` (`zstd -22`).

## Known Limits & Intentional Trade-Offs

- `kyokai-update` checks SHA-256 against `kyokai-update-manifest.sha256` from GitHub Releases over HTTPS (no GPG signing yet).
- `waybar` and `pcmanfm` are intentionally kept in `labwc` (requested by the user).
- `kyokai-storage` remains embedded in `kyokai-ctl` (UI extracted to `installer/src/storage_ui.html`).
- `linux-cachyos` + backup `linux-lts` + `NVIDIA Open` DKMS has not been tested on physical NVIDIA hardware (`linux-cachyos-headers` already depends on `clang`, `llvm`, `lld`, and `pahole>=1:1.32-2`).
- `gaming_packages()` (`lib32-vulkan-swrast` / `lib32-vulkan-nouveau`) is covered by unit tests; full `steam` download was not re-run after adding `lib32-vulkan-swrast`.
- `greetd` `10-kyokai-font.conf` drop-in (`Wants`/`After=systemd-vconsole-setup.service`) was added right before `v1.1.5` to prevent Cyrillic glyph races at first boot; not re-booted in a fresh VM solely for that drop-in.
- `screens.md` and `docs/screenshots/01..17` still show older `v1.1.3`-era captures and wording (`ranked by speed`).
- `match_snapshot_kernel` matches kernels by family (`cachyos`, `lts`, `zen`, `arch`) rather than exact version; `kyokai-rollback` warns when snapshot modules diverge from `/boot`.
- Fastfetch module percentages `(17%)`/`(0%)` retain built-in green threshold colors.

## User Preferences

- Communicates in Russian; expects concise, honest answers reporting only verified facts.
- Dislikes AI-styled boxy buttons in web UIs; prefers clean minimal dark monochrome design.
- Keeps desktop configs ready out of the box (`labwc` right-click menu: only `Terminal`, `Reconfigure`, `Exit`; `waybar`: `Apps`, workspaces `1 2 3`, clock, `CPU`, `RAM`, no `VOL`/IP).
- Multi-DE/WM installs must stay isolated and share browser cookies/logins via `gnome-keyring` (except pure KDE Plasma, which keeps KWallet untouched).
