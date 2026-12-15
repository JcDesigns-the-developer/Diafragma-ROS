# Diafragma ROS

Diafragma ROS is an independent **Arch Linux-based** distribution project by JCDesigns.

The Linux edition uses the upstream Linux kernel and Arch Linux's rolling-release package ecosystem (pacman). The original Rust kernel in `kernel/` remains a separate experimental hobby OS; it is not the kernel used by this Linux distribution.

## Current ISO foundation

- Arch Linux archiso profile for x86-64.
- Stock Arch `linux` kernel as a known-good boot and recovery kernel.
- Arch Linux firmware and common AMD, Intel and NVIDIA graphics userspace.
- XFCE + LightDM as the temporary dependable live desktop.
- Wayland platform libraries and desktop utilities for the first-party desktop project.
- NetworkManager for wired and wireless networking.
- archinstall as the initial installation path (terminal-based).
- Pacman, Flatpak and standard Linux application integration.
- GitHub Actions ISO build using a privileged Arch Linux build container.

The ISO build has completed successfully in GitHub Actions and produced an ISO and checksum artifact. The image is still a development build; it has not yet been declared boot-tested or production-ready.

## Kernel direction

Diafragma will maintain a separately named `linux-diafragma` package based on upstream Linux, with its own configuration and downstream patch set. It will retain the standard Linux userspace ABI so ordinary Linux applications continue to run. The stock Arch kernel remains installed as a recovery option until the custom kernel passes repeatable package, boot, hardware and upgrade testing.

See [kernel engineering notes](kernel/README.md).

## Desktop direction

The target desktop is a first-party Rust/Wayland compositor and shell built on Smithay. It is inspired by the clean, keyboard-first feel of well-configured tiling desktops, but it is not Hyprland, a Hyprland fork, or a renamed compositor.

Diafragma will own its compositor process, configuration, panel, launcher, workspace behavior, notifications, settings and release lifecycle. XFCE remains available as a fallback until the new session is usable and tested.

See [desktop architecture](desktop/README.md), [default configuration](desktop/diafragma.toml) and [application compatibility targets](desktop/COMPATIBILITY.md).

## Build

On Arch Linux install the build dependencies:

```sh
sudo pacman -Syu --needed archiso xorriso squashfs-tools dosfstools mtools libisoburn erofs-utils arch-install-scripts git
```

From the repository root:

```sh
sudo bash ./distro/scripts/build-iso.sh
```

The ISO and SHA-256 checksum are written to `distro/archiso/out/`.

## VM testing

Use a UEFI-capable VM with at least 4 GB RAM and 2 CPU cores. Boot without a writable host disk first. Verify BIOS/UEFI boot, LightDM/XFCE fallback, input, audio, NetworkManager, pacman synchronization, Flatpak setup and archinstall detection. Only install to a disposable virtual disk; installation can erase the selected disk.

## Repository layout

- `kernel/` — original experimental Rust kernel and framebuffer desktop.
- `distro/kernel/` — Linux kernel configuration and future downstream package.
- `distro/desktop/` — first-party Wayland desktop architecture and configuration.
- `distro/archiso/` — Archiso profile, packages and live-root configuration.
- `distro/scripts/` — local build and ISO validation scripts.
- `.github/workflows/build-iso.yml` — automated ISO build.

## Licensing

Arch Linux, the Linux kernel and included desktop/application projects retain their own upstream licenses and trademarks. Diafragma branding and first-party components are maintained separately.
