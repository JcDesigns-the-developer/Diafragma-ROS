# Diafragma ROS

Diafragma ROS is an independent **Arch Linux-based** distribution project by JCDesigns.

The Linux edition uses the upstream Linux kernel and Arch Linux's rolling-release package ecosystem (pacman). The original Rust kernel in this repository remains a separate experimental hobby kernel; it is not the kernel used by this Linux distribution.

## Current foundation

- Arch Linux archiso profile for x86-64.
- Upstream Arch linux kernel and linux-firmware.
- XFCE desktop session as a dependable initial desktop.
- LightDM graphical login.
- NetworkManager for wired and wireless networking.
- archinstall as the initial installation path (terminal-based).
- Pacman and the official Arch repositories.
- GitHub Actions ISO build using a privileged Arch Linux build container.

This is the first distribution foundation, not a claim that every planned OS feature is complete. The ISO must pass CI and be tested in a virtual machine before it should be considered installable or production-ready. The initial installer is archinstall, not a custom graphical Diafragma installer.

## Build

On Arch Linux install the build dependencies:

```sh
sudo pacman -Syu --needed archiso xorriso squashfs-tools dosfstools mtools libisoburn erofs-utils arch-install-scripts git
```

From the repository root:

```sh
sudo bash ./distro/scripts/build-iso.sh
```

The ISO and SHA-256 checksum are written to distro/archiso/out/.

## VM testing

Use a UEFI-capable VM with at least 4 GB RAM and 2 CPU cores. Boot without a writable host disk first. Verify BIOS/UEFI boot, LightDM/XFCE, input, audio, NetworkManager, pacman synchronization and archinstall detection. Only install to a disposable virtual disk; installation can erase the selected disk.

## Repository layout

- kernel/ — original experimental Rust kernel and framebuffer desktop.
- distro/archiso/ — Archiso profile, packages and live-root configuration.
- distro/scripts/ — local build and ISO validation scripts.
- .github/workflows/build-iso.yml — automated ISO build.

## Design direction

XFCE is the temporary dependable desktop while the Diafragma desktop is developed separately. The target visual direction is restrained: dark surfaces, readable typography, subtle pink/lavender accents, and no unnecessary visual effects.

See ROADMAP.md for planned work.

## Licensing

Arch Linux, the Linux kernel, XFCE, LightDM and included applications retain their own upstream licenses and trademarks.
