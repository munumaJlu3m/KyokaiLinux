set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK_DIR="${WORK_DIR:-$REPO_ROOT/build/iso-work}"
OUT_DIR="${OUT_DIR:-$REPO_ROOT/out}"
ISO_DATE="$(date -u +%Y.%m.%d)"
ISO_LABEL="KYOKAI_$(date -u +%Y%m)"
ISO_FILE="$OUT_DIR/kyokai-linux-${ISO_DATE}-x86_64.iso"

if [ "$(id -u)" -ne 0 ]; then
    echo "Run as root: sudo bash scripts/build-iso.sh"
    exit 1
fi

for tool in pacstrap mksquashfs xorriso limine cargo; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Missing required tool: $tool"
        exit 1
    fi
done

cleanup() {
    if mountpoint -q "$WORK_DIR/airootfs" 2>/dev/null; then
        umount -R "$WORK_DIR/airootfs" 2>/dev/null || true
    fi
}
trap cleanup EXIT

echo "Building KyokaiLinux installer binaries..."
if [ -n "${SUDO_USER:-}" ]; then
    su - "$SUDO_USER" -c "cd '$REPO_ROOT/installer' && cargo build --release"
else
    (cd "$REPO_ROOT/installer" && cargo build --release)
fi

cleanup
rm -rf "$WORK_DIR"
mkdir -p "$WORK_DIR/airootfs" "$WORK_DIR/iso/kyokai/boot/x86_64" "$WORK_DIR/iso/kyokai/x86_64" "$WORK_DIR/iso/boot/limine" "$WORK_DIR/iso/EFI/BOOT" "$OUT_DIR"

mapfile -t PKGS < <(grep -v '^[[:space:]]*$' "$REPO_ROOT/archiso/packages.x86_64")
echo "Bootstrapping minimal live rootfs (${#PKGS[@]} packages)..."
pacstrap -C "$REPO_ROOT/archiso/pacman.conf" -c -G -M "$WORK_DIR/airootfs" "${PKGS[@]}"

echo "Copying KyokaiLinux live configuration and binaries..."
cp -a "$REPO_ROOT/archiso/airootfs/." "$WORK_DIR/airootfs/"
cp "$REPO_ROOT/installer/target/release/kyokai-installer" "$WORK_DIR/airootfs/usr/local/bin/kyokai-installer"
cp "$REPO_ROOT/installer/target/release/kyokai-ctl" "$WORK_DIR/airootfs/usr/local/bin/kyokai-ctl"
for cmd in kyokai-update kyokai-status kyokai-doctor kyokai-clean kyokai-export kyokai-restore kyokai-rollback kyokai-mirrors kyokai-limine kyokai-boot-repair kyokai-news kyokai-balance kyokai-nodatacow kyokai-welcome kyokai-fastfetch kyokai-storage kyokai-screenshot; do
    ln -sf /usr/local/bin/kyokai-ctl "$WORK_DIR/airootfs/usr/local/bin/$cmd"
done
chmod 755 "$WORK_DIR/airootfs/usr/local/bin/kyokai-installer" "$WORK_DIR/airootfs/usr/local/bin/kyokai-ctl"
cp "$REPO_ROOT/archiso/mkinitcpio-live.conf" "$WORK_DIR/airootfs/etc/mkinitcpio-live.conf"
cp "$REPO_ROOT/system/systemd/zram-generator.conf" "$WORK_DIR/airootfs/etc/systemd/zram-generator.conf"
mkdir -p "$WORK_DIR/airootfs/etc/systemd/journald.conf.d"
cp "$REPO_ROOT/system/systemd/journald.conf.d/00-kyokai.conf" "$WORK_DIR/airootfs/etc/systemd/journald.conf.d/00-kyokai.conf"

mount --bind "$WORK_DIR/airootfs" "$WORK_DIR/airootfs"
arch-chroot "$WORK_DIR/airootfs" locale-gen
arch-chroot "$WORK_DIR/airootfs" pacman-key --init
arch-chroot "$WORK_DIR/airootfs" pacman-key --populate archlinux
arch-chroot "$WORK_DIR/airootfs" systemctl enable NetworkManager.service
KVER="$(basename "$(find "$WORK_DIR/airootfs/usr/lib/modules" -mindepth 1 -maxdepth 1 -type d | head -n 1)")"
arch-chroot "$WORK_DIR/airootfs" mkinitcpio -c /etc/mkinitcpio-live.conf -k "$KVER" -g /boot/initramfs-linux.img
umount -R "$WORK_DIR/airootfs"

cp "$WORK_DIR/airootfs/boot/vmlinuz-linux" "$WORK_DIR/iso/kyokai/boot/x86_64/vmlinuz-linux"
cp "$WORK_DIR/airootfs/boot/initramfs-linux.img" "$WORK_DIR/iso/kyokai/boot/x86_64/initramfs-linux.img"

echo "Trimming live rootfs locales, docs, headers, and static libs..."
rm -rf "$WORK_DIR/airootfs/usr/share/doc"/* \
       "$WORK_DIR/airootfs/usr/share/man"/* \
       "$WORK_DIR/airootfs/usr/share/info"/* \
       "$WORK_DIR/airootfs/usr/share/gtk-doc"/* \
       "$WORK_DIR/airootfs/usr/include"/* \
       "$WORK_DIR/airootfs/var/cache/pacman/pkg"/* \
       "$WORK_DIR/airootfs/boot/initramfs-linux.img" \
       "$WORK_DIR/airootfs/boot/initramfs-linux-fallback.img" \
       "$WORK_DIR/airootfs/boot/vmlinuz-linux"
find "$WORK_DIR/airootfs/usr/share/locale" -mindepth 1 -maxdepth 1 ! -name 'en_US*' ! -name 'locale.alias' -exec rm -rf {} + 2>/dev/null || true
find "$WORK_DIR/airootfs/usr/share/i18n/charmaps" -type f ! -name 'UTF-8.gz' -delete 2>/dev/null || true
find "$WORK_DIR/airootfs/usr/share/i18n/locales" -type f ! -name 'en_US' ! -name 'C' ! -name 'POSIX' ! -name 'i18n*' ! -name 'translit*' ! -name 'iso14651*' -delete 2>/dev/null || true
find "$WORK_DIR/airootfs/usr/lib" -name '*.a' -delete 2>/dev/null || true
find "$WORK_DIR/airootfs" -type d -name '__pycache__' -exec rm -rf {} + 2>/dev/null || true

echo "Compressing airootfs.sfs with zstd level 22..."
mksquashfs "$WORK_DIR/airootfs" "$WORK_DIR/iso/kyokai/x86_64/airootfs.sfs" -comp zstd -Xcompression-level 22 -b 1M -noappend
sha512sum "$WORK_DIR/iso/kyokai/x86_64/airootfs.sfs" > "$WORK_DIR/iso/kyokai/x86_64/airootfs.sha512"

echo "Installing Limine BIOS + UEFI boot files into ISO..."
cp /usr/share/limine/limine-bios.sys "$WORK_DIR/iso/boot/limine/"
cp /usr/share/limine/limine-bios-cd.bin "$WORK_DIR/iso/boot/limine/"
cp /usr/share/limine/limine-uefi-cd.bin "$WORK_DIR/iso/boot/limine/"
cp /usr/share/limine/BOOTX64.EFI "$WORK_DIR/iso/EFI/BOOT/"
sed "s/%ISO_LABEL%/$ISO_LABEL/g" "$REPO_ROOT/archiso/limine.conf.in" > "$WORK_DIR/iso/boot/limine/limine.conf"
cp "$WORK_DIR/iso/boot/limine/limine.conf" "$WORK_DIR/iso/EFI/BOOT/limine.conf"

xorriso -as mkisofs \
    -volid "$ISO_LABEL" \
    -R -r -J \
    -b boot/limine/limine-bios-cd.bin \
    -no-emul-boot -boot-load-size 4 -boot-info-table \
    --efi-boot boot/limine/limine-uefi-cd.bin \
    -efi-boot-part --efi-boot-image --protective-msdos-label \
    "$WORK_DIR/iso" -o "$ISO_FILE"

limine bios-install "$ISO_FILE"
(cd "$(dirname "$ISO_FILE")" && sha256sum "$(basename "$ISO_FILE")") > "${ISO_FILE}.sha256"

echo "Built ISO: $ISO_FILE"
du -h "$ISO_FILE"
