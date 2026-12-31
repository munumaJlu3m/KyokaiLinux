set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${BUILD_DIR:-$REPO_ROOT/build/gaming-kernel}"
OUT_DIR="${OUT_DIR:-$REPO_ROOT/out/gaming-kernel}"
KVER_SHORT="${KVER_SHORT:-6.18.71}"
JOBS="${JOBS:-$(nproc)}"

mkdir -p "$BUILD_DIR" "$OUT_DIR"
cd "$BUILD_DIR"

MAJOR="${KVER_SHORT%%.*}"
TARBALL="linux-${KVER_SHORT}.tar.xz"
BASE_URL="https://cdn.kernel.org/pub/linux/kernel/v${MAJOR}.x"

if [ ! -f "$TARBALL" ]; then
    curl -fsSL "${BASE_URL}/${TARBALL}" -o "$TARBALL"
fi
curl -fsSL "${BASE_URL}/sha256sums.asc" -o sha256sums.asc
EXPECTED_SHA="$(awk -v t="$TARBALL" '$2 == t {print $1}' sha256sums.asc | head -n 1)"
if [ -z "$EXPECTED_SHA" ]; then
    echo "Could not find SHA256 for ${TARBALL} in sha256sums.asc"
    exit 1
fi
ACTUAL_SHA="$(sha256sum "$TARBALL" | awk '{print $1}')"
if [ "$EXPECTED_SHA" != "$ACTUAL_SHA" ]; then
    echo "SHA256 mismatch for ${TARBALL}"
    exit 1
fi

if [ ! -d "linux-${KVER_SHORT}" ]; then
    tar -xf "$TARBALL"
fi

cat > PKGBUILD <<EOF
pkgname=('linux-kyokai-gaming' 'linux-kyokai-gaming-headers')
pkgver=${KVER_SHORT}
pkgrel=1
arch=('x86_64')
url='https://github.com/munumaJlu3m/KyokaiLinux'
license=('GPL-2.0-only')
makedepends=('bc' 'cpio' 'gettext' 'libelf' 'pahole' 'perl' 'python' 'tar' 'xz' 'zstd')
options=('!strip' '!debug')

build() {
    cd "\$startdir/linux-\${pkgver}"
    make x86_64_defconfig
    scripts/kconfig/merge_config.sh -m .config "$REPO_ROOT/kernel/gaming-10400f/config.fragment"
    make olddefconfig
    KCFLAGS="-O2 -march=skylake -mtune=skylake -pipe" make -j"${JOBS}" bzImage modules
}

package_linux-kyokai-gaming() {
    pkgdesc='KyokaiLinux gaming kernel tuned for i5-10400F, RTX 3050, desktop Ethernet'
    depends=('coreutils' 'initramfs' 'kmod')
    cd "\$startdir/linux-\${pkgver}"
    local kernver
    kernver="\$(make -s kernelrelease)"
    local moddir="\$pkgdir/usr/lib/modules/\${kernver}"
    install -Dm644 arch/x86/boot/bzImage "\$moddir/vmlinuz"
    install -Dm644 arch/x86/boot/bzImage "\$pkgdir/boot/vmlinuz-linux-kyokai-gaming"
    make INSTALL_MOD_PATH="\$pkgdir/usr" INSTALL_MOD_STRIP=1 modules_install
    rm -f "\$moddir/build"
    printf 'linux-kyokai-gaming\n' | install -Dm644 /dev/stdin "\$moddir/pkgbase"
    printf '%s\n' \
        'ALL_kver="/boot/vmlinuz-linux-kyokai-gaming"' \
        "PRESETS=('default')" \
        "default_image=\"/boot/initramfs-linux-kyokai-gaming.img\"" \
        | install -Dm644 /dev/stdin "\$pkgdir/etc/mkinitcpio.d/linux-kyokai-gaming.preset"
}

package_linux-kyokai-gaming-headers() {
    pkgdesc='Headers for linux-kyokai-gaming (for nvidia-open-dkms)'
    depends=('pahole')
    cd "\$startdir/linux-\${pkgver}"
    local kernver
    kernver="\$(make -s kernelrelease)"
    local builddir="\$pkgdir/usr/lib/modules/\${kernver}/build"
    install -Dt "\$builddir" -m644 .config Makefile Module.symvers System.map
    install -Dt "\$builddir/kernel" -m644 kernel/Makefile
    install -Dt "\$builddir/arch/x86" -m644 arch/x86/Makefile
    cp -t "\$builddir" -a scripts include
    cp -t "\$builddir/arch/x86" -a arch/x86/include
    install -Dt "\$builddir/arch/x86/kernel" -m644 arch/x86/kernel/asm-offsets.s
    if [ -x tools/objtool/objtool ]; then
        install -Dt "\$builddir/tools/objtool" -m755 tools/objtool/objtool
    fi
}
EOF

makepkg -f --skipinteg
cp -f linux-kyokai-gaming-*.pkg.tar.zst "$OUT_DIR/"
echo "Built packages in $OUT_DIR:"
ls -lh "$OUT_DIR"
