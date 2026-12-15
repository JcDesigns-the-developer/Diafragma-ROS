# Diafragma ROS roadmap

Only mark work complete after it has been built and tested.

## Phase 1 — Arch-based bootable foundation

- [x] Select Arch Linux and upstream Linux as the base.
- [x] Add an x86-64 Archiso profile.
- [x] Define desktop, firmware, networking and Linux application packages.
- [x] Add local build and ISO validation scripts.
- [x] Add CI to build and publish the ISO and checksum.
- [x] Produce a successful CI ISO build.
- [ ] Boot-test BIOS and UEFI in QEMU.
- [ ] Verify live networking, audio, graphics, pacman and Flatpak.
- [ ] Verify archinstall on a disposable virtual disk.
- [ ] Verify the installed system boots without the live USB.

## Phase 2 — Diafragma Linux kernel

- [x] Define a separate Linux kernel configuration fragment and engineering contract.
- [ ] Create and build the `linux-diafragma` Arch package from traceable upstream Linux sources.
- [ ] Maintain downstream patches and kernel release notes.
- [ ] Keep the stock Arch kernel installed as a recovery entry.
- [ ] Test modules, initramfs, graphics, networking, suspend/resume and upgrades.
- [ ] Make the custom kernel the default only after successful VM and hardware tests.

## Phase 3 — First-party Wayland desktop

- [x] Define the first-party Smithay-based compositor architecture.
- [x] Define the Diafragma desktop configuration format and visual design tokens.
- [x] Add Wayland/XWayland, portal and desktop utility foundations to the image.
- [ ] Create the Rust compositor workspace and Smithay backend.
- [ ] Implement output/input discovery, rendering and a reliable session lifecycle.
- [ ] Implement window management, workspaces, focus and keyboard bindings.
- [ ] Build the first-party panel, launcher, notifications and quick settings.
- [ ] Integrate PipeWire, portals, clipboard, drag-and-drop and XWayland.
- [ ] Add settings UI, wallpaper handling and session recovery.
- [ ] Replace XFCE as the default only after feature and stability testing.

## Phase 4 — installation and system management

- [ ] Build a Diafragma-branded graphical installer.
- [ ] Validate UEFI and legacy BIOS installation.
- [ ] Validate ext4 and Btrfs, plus optional encrypted root.
- [ ] Add first-boot user setup and hardware detection.
- [ ] Add safe update, recovery and rollback documentation.
- [ ] Add release signing and published checksums.

## Phase 5 — packages and hardware

- [ ] Maintain a signed Diafragma pacman repository.
- [ ] Package first-party apps and desktop components as Arch packages.
- [ ] Document optional AUR usage and package review policy.
- [ ] Add tested firmware and graphics profiles.
- [ ] Add automated install, boot and upgrade tests.

## Scope and compatibility

The distribution uses the upstream Linux kernel with a planned downstream `linux-diafragma` package. The Rust hobby kernel remains separate. Standard Linux applications continue to use the Linux userspace ABI; native Wayland, XWayland, XDG portals, pacman and optional Flatpak are compatibility targets. AUR packages are community-maintained build recipes, not official binary repository packages.

The initial ISO is a development image, not a production release until VM and hardware testing is documented.
