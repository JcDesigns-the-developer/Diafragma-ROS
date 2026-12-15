# Diafragma ROS

Diafragma ROS is an independent Linux distribution project by JCDesigns.

The distribution is built on the **upstream Linux kernel** and Debian 13 (Trixie). The existing Rust kernel in the repository remains an experimental kernel project; it is not used as the Linux distribution kernel.

## Current foundation

- Debian Live / live-build image pipeline for x86-64 (amd64).
- Upstream Debian Linux kernel and firmware packages.
- XFCE desktop session as the initial, reliable desktop foundation.
- NetworkManager for wired and wireless networking.
- Calamares graphical installer framework.
- Debian APT repositories and native .deb package management.
- Reproducible GitHub Actions ISO build and artifact upload.

This is the first distribution foundation, not a claim that every planned OS feature is complete. The first ISO must pass CI and be tested in a virtual machine before it should be considered installable or production-ready.

## Build requirements

Build on Debian 13 (Trixie) or a compatible Debian environment with root access:

```sh
sudo apt update
sudo apt install live-build debootstrap xorriso squashfs-tools \
  grub-pc-bin grub-efi-amd64-bin mtools dosfstools isolinux syslinux-common
```

From the repository root:

```sh
sudo bash ./distro/scripts/build-iso.sh
```

The expected output is:

`distro/live-build/live-image-amd64.hybrid.iso`

The script prints a SHA-256 checksum when the build completes.

## Test in a VM

Use a UEFI-capable virtual machine with at least 4 GB RAM and 2 CPU cores. Boot the ISO without attaching a writable host disk first. Verify:

1. The ISO boots in UEFI mode (and BIOS mode if available).
2. The live desktop starts and the keyboard, mouse, display and terminal work.
3. NetworkManager can connect to a virtual Ethernet network.
4. APT can refresh package metadata.
5. Calamares launches and correctly detects the virtual disk.

Only test installation against a disposable virtual disk. Installing an OS can erase the selected disk.

## Repository layout

- `kernel/` — original experimental Rust kernel and framebuffer desktop work.
- `distro/live-build/` — Debian Live image configuration.
- `distro/scripts/` — local build and ISO validation scripts.
- `.github/workflows/build-iso.yml` — automated ISO build.

## Design direction

The initial image uses XFCE to provide a dependable, usable desktop while the Diafragma desktop is developed as a separate userspace project. The target visual direction is restrained: dark surfaces, readable typography, subtle pink/lavender accents, and no unnecessary visual effects.

## Roadmap

See [ROADMAP.md](ROADMAP.md).

## License

The distribution configuration in this repository is provided under the repository's license. Debian, Linux, XFCE, Calamares and included applications retain their own upstream licenses and trademarks.
