iso_name="kyokai-linux"
iso_label="KYOKAI_$(date -u +%Y%m)"
iso_publisher="Kyōkai [境界] <https://github.com/munumaJlu3m/KyokaiLinux>"
iso_application="Kyōkai [境界] Minimalist Live Installer"
iso_version="$(date -u +%Y.%m.%d)"
install_dir="kyokai"
bootmodes=('bios.syslinux.mbr' 'bios.syslinux.eltorito' 'uefi-x64.systemd-boot.esp' 'uefi-x64.systemd-boot.eltorito')
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '19' '-b' '1M')
file_permissions=(
  ["/etc/shadow"]="0:0:400"
  ["/root"]="0:0:750"
  ["/usr/local/bin/kyokai-installer"]="0:0:755"
  ["/usr/local/bin/kyokai-ctl"]="0:0:755"
)
