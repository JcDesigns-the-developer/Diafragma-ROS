#!/usr/bin/env bash
# shellcheck disable=SC2034

iso_name="diafragma-ros"
iso_label="DIAFRAGMA_$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m)"
iso_publisher="JCDesigns <https://github.com/JcDesigns-the-developer>"
iso_application="Diafragma ROS Arch Linux Live"
iso_version="$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y.%m.%d)"
install_dir="diafragma"
buildmodes=('iso')
bootmodes=('bios.syslinux' 'uefi.systemd-boot')
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '8')
file_permissions=(
  ["/root/customize_airootfs.sh"]="0:0:755"
)
