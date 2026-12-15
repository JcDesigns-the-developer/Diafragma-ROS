#!/usr/bin/env bash
set -Eeuo pipefail

ln -sf /usr/share/zoneinfo/UTC /etc/localtime
sed -i 's/^#en_US.UTF-8 UTF-8/en_US.UTF-8 UTF-8/' /etc/locale.gen
locale-gen
printf 'LANG=en_US.UTF-8\n' > /etc/locale.conf
printf 'KEYMAP=us\n' > /etc/vconsole.conf
printf 'diafragma-live\n' > /etc/hostname

if ! id diafragma >/dev/null 2>&1; then
    useradd --create-home --groups wheel,audio,video,storage,optical --shell /bin/bash diafragma
fi
passwd --delete diafragma
install -d -m 0750 /etc/sudoers.d
printf '%%wheel ALL=(ALL:ALL) NOPASSWD: ALL\n' > /etc/sudoers.d/10-diafragma-live
chmod 0440 /etc/sudoers.d/10-diafragma-live

install -d /etc/lightdm
cat > /etc/lightdm/lightdm.conf <<'LIGHTDM'
[Seat:*]
greeter-session=lightdm-gtk-greeter
user-session=xfce
autologin-user=diafragma
autologin-user-timeout=0
LIGHTDM

install -d /etc/gtk-3.0
cat > /etc/gtk-3.0/settings.ini <<'GTK'
[Settings]
gtk-theme-name=Adwaita-dark
gtk-icon-theme-name=Adwaita
gtk-font-name=Noto Sans 10
gtk-application-prefer-dark-theme=1
GTK

cat > /etc/diafragma-release <<'RELEASE'
NAME="Diafragma ROS"
ID=diafragma
ID_LIKE=arch
PRETTY_NAME="Diafragma ROS (Arch Linux based)"
VERSION="Rolling"
VERSION_ID=rolling
BUILD_ID=live
KERNEL=linux
RELEASE

cat > /etc/os-release <<'OSRELEASE'
NAME="Diafragma ROS"
ID=diafragma
ID_LIKE=arch
PRETTY_NAME="Diafragma ROS (Arch Linux based)"
ANSI_COLOR="1;35"
HOME_URL="https://github.com/JcDesigns-the-developer/Diafragma-ROS"
DOCUMENTATION_URL="https://github.com/JcDesigns-the-developer/Diafragma-ROS"
BUG_REPORT_URL="https://github.com/JcDesigns-the-developer/Diafragma-ROS/issues"
LOGO=archlinux
OSRELEASE

cat > /etc/issue <<'ISSUE'
Diafragma ROS - Arch Linux based live environment
Kernel: \r
ISSUE

install -d /usr/share/applications
cat > /usr/share/applications/diafragma-installer.desktop <<'DESKTOP'
[Desktop Entry]
Name=Install Diafragma ROS
Comment=Install Diafragma ROS using the Arch installer
Exec=xfce4-terminal --title="Diafragma Installer" --command="sudo archinstall"
Icon=system-software-install
Terminal=false
Type=Application
Categories=System;
DESKTOP

systemctl enable NetworkManager.service
systemctl enable lightdm.service
systemctl enable systemd-timesyncd.service
