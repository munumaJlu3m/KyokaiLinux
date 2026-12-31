set -euo pipefail

ISO_PATH="${1:-$(ls -t out/kyokai-linux-*-x86_64.iso 2>/dev/null | head -n 1)}"
MODE="${2:-uefi}"
DISK_IMG="${DISK_IMG:-/tmp/kyokai-test-disk.qcow2}"

if [ -z "$ISO_PATH" ] || [ ! -f "$ISO_PATH" ]; then
    echo "Usage: bash scripts/test-iso-qemu.sh <path-to-iso> [uefi|bios]"
    exit 1
fi

if [ ! -f "$DISK_IMG" ]; then
    qemu-img create -f qcow2 "$DISK_IMG" 32G
fi

ARGS=(
    -machine q35
    -m 4096
    -smp 4
    -enable-kvm
    -drive "file=$DISK_IMG,format=qcow2,if=virtio"
    -cdrom "$ISO_PATH"
    -boot d
    -netdev user,id=net0
    -device virtio-net-pci,netdev=net0
)

if [ "$MODE" = "uefi" ]; then
    OVMF_CODE="/usr/share/edk2/x64/OVMF_CODE.4m.fd"
    OVMF_VARS="/tmp/kyokai-ovmf-vars.fd"
    if [ ! -f "$OVMF_VARS" ]; then
        cp /usr/share/edk2/x64/OVMF_VARS.4m.fd "$OVMF_VARS"
    fi
    ARGS+=(
        -drive "if=pflash,format=raw,readonly=on,file=$OVMF_CODE"
        -drive "if=pflash,format=raw,file=$OVMF_VARS"
    )
fi

if [ ! -w /dev/kvm ]; then
    ARGS=("${ARGS[@]/-enable-kvm/}")
fi

exec qemu-system-x86_64 "${ARGS[@]}"
