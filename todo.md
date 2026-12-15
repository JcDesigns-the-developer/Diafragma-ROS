# Diafragma OS — engineering roadmap

This is an independent operating system, not a Linux distribution.

## Phase 0 — Existing kernel foundation
- [x] Rust freestanding x86-64 kernel workspace.
- [x] Limine boot path.
- [x] GDT and IDT initialization.
- [x] Paging inspection and early page-table operations.
- [x] Physical frame allocator foundation.
- [x] PS/2 keyboard input.
- [x] Framebuffer text and basic graphics.
- [x] RAM filesystem and basic file syscalls.
- [x] SYSCALL/SYSRET entry path and experimental ring-3 test code.
- [ ] Document and test kernel invariants.
- [ ] Add automated QEMU boot tests and serial assertions.

## Phase 1 — Process-capable kernel
- [ ] Define the native Diafragma syscall ABI and versioning rules.
- [ ] Implement interrupt-safe scheduling and context switching.
- [ ] Implement task/process/thread structures and lifecycle.
- [ ] Implement ring-3 isolation, per-process address spaces and guarded user copies.
- [ ] Replace fixed test stacks with per-thread kernel/user stacks.
- [ ] Implement timers, sleep, wait queues and synchronization primitives.
- [ ] Implement kernel heap allocation and robust physical/virtual memory management.
- [ ] Add SMP initialization and per-CPU state.
- [ ] Add panic reporting, kernel logs and crash diagnostics.

## Phase 2 — Native operating-system services
- [ ] Design a stable VFS interface and mount model.
- [ ] Implement persistent disk drivers and partition discovery.
- [ ] Add a documented native filesystem.
- [ ] Add PCI enumeration and a driver model.
- [ ] Add AHCI/NVMe storage support.
- [ ] Add USB host, HID keyboard and mouse support.
- [ ] Add graphics device/display abstraction and GPU acceleration strategy.
- [ ] Add audio device abstraction.
- [ ] Add network stack, Ethernet/Wi-Fi driver architecture and sockets.
- [ ] Implement user-space init, service manager, logging and device manager.
- [ ] Implement users, groups, permissions, capabilities and security boundaries.

## Phase 3 — Native userland and desktop
- [ ] Define native executable format and loader.
- [ ] Build a C ABI/libc-like runtime and Rust SDK.
- [ ] Build shell, terminal, file manager and system tools.
- [ ] Build the native compositor/window server and graphics toolkit.
- [ ] Implement the Diafragma desktop shell, panel, launcher, workspaces and settings.
- [ ] Implement fonts, input methods, clipboard, accessibility and notifications.
- [ ] Implement native app packaging, signing, installation and updates.

## Phase 4 — Linux application compatibility
- [ ] ELF64 loader with Linux-compatible process startup.
- [ ] Linux syscall translation layer implemented by Diafragma kernel services.
- [ ] Linux ABI thread, clone, signal, futex and TLS behavior.
- [ ] Linux-compatible memory mapping, file descriptors, pipes and epoll.
- [ ] Linux-compatible sockets and networking behavior.
- [ ] Linux filesystem interface compatibility (/proc, /sys and device conventions as needed).
- [ ] Linux userspace loader and shared-library search behavior.
- [ ] Compatibility runtime for glibc and common language runtimes.
- [ ] GUI application display/audio bridge.
- [ ] Build a Linux application test suite and publish per-app results.

## Phase 5 — macOS application compatibility
- [ ] Mach-O executable and universal/fat binary inspection.
- [ ] x86-64 Mach-O loader for the first supported macOS target.
- [ ] Darwin syscall and process ABI translation.
- [ ] dyld-compatible dynamic library loading and symbol resolution.
- [ ] CoreFoundation and Foundation-compatible runtime strategy.
- [ ] Objective-C runtime and required language runtime support.
- [ ] App bundle structure, Info.plist and resource handling.
- [ ] Graphics/windowing compatibility strategy for AppKit and Metal-dependent apps.
- [ ] Audio, media, fonts, input and other framework compatibility.
- [ ] Application-specific compatibility tests and documented limitations.
- [ ] ARM64 kernel port and translation strategy before promising Apple Silicon-only apps.

## Phase 6 — Installer and release engineering
- [ ] Native installer and partition manager.
- [ ] Bootable UEFI image built from Diafragma kernel and first-party userland.
- [ ] Secure boot/signing design.
- [ ] Recovery environment and safe system update mechanism.
- [ ] Reproducible builds, release manifests and checksums.
- [ ] Hardware compatibility matrix and supported-device policy.
- [ ] VM and physical-hardware release qualification.

## Non-negotiable architecture rules
1. Diafragma boots its own kernel.
2. No Linux, XNU/macOS or BSD kernel is shipped, booted or required.
3. Linux and macOS compatibility are ABI/runtime layers over Diafragma kernel services.
4. Third-party libraries may be reused where licensed, but do not replace the kernel.
5. Compatibility is never claimed without tests.
6. The native Diafragma ABI remains first-class.
