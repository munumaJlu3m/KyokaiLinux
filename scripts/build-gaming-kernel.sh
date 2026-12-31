set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${BUILD_DIR:-$REPO_ROOT/build/gaming-kernel}"
OUT_DIR="${OUT_DIR:-$REPO_ROOT/out/gaming-kernel}"
KVER_SHORT="${KVER_SHORT:-6.18.71}"
JOBS="${JOBS:-$(nproc)}"

mkdir -p "$BUILD_DIR" "$OUT_DIR"
cd "$BUILD_DIR"

if [ ! -d "linux-${KVER_SHORT}" ]; then
    MAJOR="${KVER_SHORT%%.*}"
    TARBALL="linux-${KVER_SHORT}.tar.xz"
    curl -fsSL "https://cdn.kernel.org/pub/linux/kernel/v${MAJOR}.x/${TARBALL}" -o "$TARBALL"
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
options=('!strip')

build() {
    cd "\$startdir/linux-\${pkgver}"
    make x86_64_defconfig
    scripts/kconfig/merge_config.sh -m .config "$REPO_ROOT/kernel/gaming-10400f/config.fragment"
    make olddefconfig
    KCFLAGS="-O3 -march=skylake -mtune=skylake -pipe" make -j"${JOBS}" bzImage modules
}

package_linux-kyokai-gaming() {
    pkgdesc='KyokaiLinux gaming kernel tuned for i5-10400F, RTX 3050, desktop Ethernet'
    depends=('coreutils' 'initramfs' 'kmod')
    cd "\$startdir/linux-\${pkgver}"
    local kernver
    kernver="\$(make -s kernelrelease)"
    install -Dm644 arch/x86/boot/bzImage "\$pkgdir/boot/vmlinuz-linux-kyokai-gaming"
    make INSTALL_MOD_PATH="\$pkgdir/usr" INSTALL_MOD_STRIP=1 modules_install
    rm -f "\$pkgdir/usr/lib/modules/\${kernver}/build"
    printf 'linux-kyokai-gaming\n' | install -Dm644 /dev/stdin "\$pkgdir/usr/lib/modules/\${kernver}/pkgbase"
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
}
EOF

makepkg -f --skipinteg
cp -f linux-kyokai-gaming-*.pkg.tar.zst "$OUT_DIR/"
echo "Built packages in $OUT_DIR:"
ls -lh "$OUT_DIR"
