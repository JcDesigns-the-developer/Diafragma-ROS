# Diafragma ROS roadmap

Only mark work complete after it has been built and tested.

## Phase 1 — Arch-based bootable foundation

- [x] Select upstream Linux kernel and Arch Linux as the base.
- [x] Add an amd64 Archiso profile.
- [x] Define desktop, firmware and networking packages.
- [x] Add local build and ISO validation scripts.
- [x] Add CI to build and publish the ISO as an artifact.
- [ ] Produce the first successful CI ISO.
- [ ] Boot-test BIOS and UEFI in QEMU.
- [ ] Verify live networking, audio, graphics and pacman.
- [ ] Verify archinstall on a disposable virtual disk.
- [ ] Verify the installed system boots without the live USB.

## Phase 2 — Diafragma identity and desktop

- [ ] Create Diafragma GTK theme, icon treatment, wallpaper and login branding.
- [ ] Create a first-party desktop shell in Rust.
- [ ] Implement panel, launcher, notifications and session controls.
- [ ] Implement file manager and terminal integration.
- [ ] Add persistent desktop settings.
- [ ] Replace XFCE only after feature parity and stability testing.

## Phase 3 — installation and system management

- [ ] Build a Diafragma-branded graphical installer.
- [ ] Validate UEFI and legacy BIOS installation.
- [ ] Validate ext4 and Btrfs, plus optional encrypted root.
- [ ] Add first-boot user setup and hardware detection.
- [ ] Add safe update, recovery and rollback documentation.
- [ ] Add release signing and published checksums.

## Phase 4 — packages and hardware

- [ ] Maintain a signed Diafragma pacman repository.
- [ ] Package first-party apps as Arch packages.
- [ ] Document optional AUR usage and package review policy.
- [ ] Add tested firmware and graphics profiles.
- [ ] Add automated install, boot and upgrade tests.

## Scope

The Linux kernel is upstream Linux; the Rust hobby kernel remains separate. Arch is rolling-release and uses pacman. AUR packages are community-maintained build recipes, not official binary repository packages. The first ISO is a development image, not a production release until VM and hardware testing is documented.
