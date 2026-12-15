# Diafragma ROS roadmap

This roadmap distinguishes working distribution infrastructure from future work. A checked item should only be marked complete after it has been built and tested.

## Phase 1 — bootable distribution foundation

- [x] Select upstream Linux kernel and Debian Trixie as the base.
- [x] Add an amd64 Debian Live build configuration.
- [x] Define a desktop and networking package set.
- [x] Add local build and ISO validation scripts.
- [x] Add CI to build and publish the ISO as a workflow artifact.
- [ ] Produce the first successful CI ISO.
- [ ] Boot-test BIOS and UEFI paths in QEMU.
- [ ] Verify live networking, audio, graphics and package management.
- [ ] Verify Calamares installation to a disposable virtual disk.
- [ ] Verify the installed system boots independently of the live USB.

## Phase 2 — Diafragma identity and desktop

- [ ] Create Diafragma GTK theme, icon treatment, wallpaper and login branding.
- [ ] Create a first-party desktop shell in Rust.
- [ ] Implement panel, application launcher, notifications and session controls.
- [ ] Implement file manager and terminal integration.
- [ ] Add desktop settings with persistent user preferences.
- [ ] Replace the initial XFCE session only after feature parity and stability testing.

## Phase 3 — installation and system management

- [ ] Ship Diafragma-specific Calamares branding and installer configuration.
- [ ] Validate UEFI and legacy BIOS installation.
- [ ] Validate ext4 installation and optional encrypted root.
- [ ] Add first-boot user setup and hardware detection.
- [ ] Add safe update, recovery and rollback documentation.
- [ ] Add release signing and published checksums.

## Phase 4 — packages and hardware support

- [ ] Maintain a Diafragma APT repository and package signing key.
- [ ] Package first-party apps as .deb packages.
- [ ] Add Flatpak support as an optional application source.
- [ ] Add tested firmware and graphics driver profiles.
- [ ] Add automated install, boot and upgrade tests.

## Scope notes

- Linux kernel means the upstream Linux kernel; the Rust hobby kernel remains separate.
- Debian packages are the native base. AUR is Arch-specific and will not be made directly compatible with Debian. If desired, an AUR-like community build service can be designed later without pretending it is pacman/AUR.
- The first ISO is a development image. It is not a production release until VM and physical-hardware testing is documented.
