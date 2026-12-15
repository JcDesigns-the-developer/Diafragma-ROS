# Diafragma OS — engineering roadmap

**Scale target:** [200K+ LOC engineering program](docs/engineering/200k-line-program.md).

Diafragma is an independent operating system with its own Rust kernel, native userland and first-party desktop. It is not a Linux distribution. Linux and macOS application support are compatibility layers above Diafragma's own kernel.

**Product target:** [Diafragma Premium Experience](docs/product/premium-experience.md)

## Phase 0 — Existing kernel foundation
- [x] Rust freestanding x86-64 kernel workspace.
- [x] Limine boot path.
- [x] GDT and IDT initialization.
- [x] Paging inspection and early page-table operations.
- [x] Physical frame allocator foundation with IRQ-safe synchronization and managed-frame tracking.
- [x] IRQ-save spin locks with RAII restoration of the prior interrupt state.
- [x] PIT timer IRQ0 at 100 Hz, monotonic ticks, uptime and interrupt-driven sleep primitive.
- [x] Fixed 1 MiB kernel heap with splitting/coalescing and a boot-time allocator self-test.
- [x] Boot CPU identification and CPUID feature discovery.
- [x] PCI configuration-space enumeration and bounded device registry.
- [x] PS/2 keyboard input with synchronized kernel/user queues and overflow counters.
- [x] Serialized COM1 logging.
- [x] Framebuffer text and basic graphics.
- [x] RAM filesystem and basic file syscalls.
- [x] SYSCALL/SYSRET entry path and experimental ring-3 test code.
- [ ] Document and test kernel invariants.
- [ ] Add automated QEMU boot tests and serial assertions.

## Phase 1 — A safe, process-capable kernel
- [ ] Define the native Diafragma syscall ABI and versioning rules.
- [ ] Implement interrupt-safe scheduling and context switching.
- [ ] Implement task/process/thread structures and lifecycle.
- [ ] Implement ring-3 isolation, per-process address spaces and safe user-copy routines.
- [ ] Replace fixed test stacks with per-thread kernel/user stacks.
- [x] Implement early timer, uptime, sleep primitive and IRQ-safe synchronization primitives.
- [ ] Implement scheduler-integrated wait queues and timeout management.
- [x] Implement a fixed early kernel heap arena; [ ] implement growable virtual-memory-backed heap.
- [ ] Add SMP initialization and per-CPU state.
- [ ] Add panic reporting, kernel logs and crash diagnostics.

## Phase 2 — Native operating-system services
- [x] Implement initial VFS path canonicalization and root RAMFS mount namespace; [ ] add directory nodes, stable backend interfaces and mount lifecycle.
- [ ] Implement persistent block storage, partition discovery and a native filesystem.
- [x] Add PCI configuration-space enumeration; [ ] implement the device/driver model.
- [ ] Add AHCI/NVMe storage support.
- [ ] Add USB host, HID keyboard and mouse support.
- [ ] Add graphics/display and audio device abstractions.
- [ ] Add network stack, Ethernet/Wi-Fi driver architecture and sockets.
- [ ] Implement userspace init, service manager, logging and device manager.
- [ ] Implement users, groups, permissions, capabilities and security boundaries.
- [ ] Define power-management and device power-state services.

## Phase 3 — Native userland and desktop
- [ ] Define native executable format and loader.
- [ ] Build C ABI/libc-like runtime and Rust SDK.
- [ ] Build native shell, terminal, file manager and system utilities.
- [ ] Build native compositor/window server and graphics toolkit.
- [ ] Implement desktop shell, panel, launcher, workspaces, notifications and settings.
- [ ] Implement fonts, input methods, clipboard, accessibility and audio routing.
- [ ] Implement signed native application packaging and installation.
- [ ] Implement native application catalog and update client.

## Phase 4 — Premium system foundations
- [ ] Build unified device/settings center and hardware inventory.
- [ ] Implement secure boot and signed system component policy.
- [ ] Implement application sandbox and permission broker.
- [ ] Implement encrypted user storage and credential vault.
- [ ] Implement firewall and per-application network policy.
- [ ] Implement transactional updates, last-known-good boot and rollback.
- [ ] Implement system snapshots, recovery environment and backup/restore.
- [ ] Implement system monitor, service manager UI and diagnostic bundles.
- [ ] Implement display profiles, multi-monitor management and power profiles.
- [ ] Implement audio routing, per-app volume and low-latency audio.
- [ ] Implement accessibility center and system-wide reduced-motion support.

## Phase 5 — Premium desktop and first-party applications
- [ ] Implement floating, tiling, tabbed and monocle workspace layouts.
- [ ] Implement window rules, scratchpad, overview and session restore.
- [ ] Implement command palette, global search and configurable launcher providers.
- [ ] Implement notification center, quick settings and clipboard history.
- [ ] Ship Diafragma Files, Terminal, Settings, Monitor, Store, Backup, Security, Capture, Archive, Connect, Studio and Help.
- [ ] Implement local screen capture/recording without watermark or account requirement.
- [ ] Implement signed app updates, app repair, rollback and per-app update policies.
- [ ] Implement theme/profile import/export and hardware-aware display layouts.

## Phase 6 — Linux application compatibility
- [ ] ELF64 loader with Linux-compatible process startup.
- [ ] Linux syscall translation layer implemented by Diafragma kernel services.
- [ ] Linux ABI thread, clone, signal, futex and TLS behavior.
- [ ] Linux-compatible memory mapping, file descriptors, pipes and epoll.
- [ ] Linux-compatible sockets and networking behavior.
- [ ] Linux filesystem interface compatibility (/proc, /sys and device conventions as needed).
- [ ] Linux userspace loader and shared-library search behavior.
- [ ] Compatibility runtime for glibc and common language runtimes.
- [ ] GUI application display/audio bridge.
- [ ] Publish a tested per-application compatibility matrix.

## Phase 7 — macOS application compatibility
- [ ] Mach-O executable and universal/fat binary inspection.
- [ ] x86-64 Mach-O loader for the first supported macOS target.
- [ ] Darwin syscall and process ABI translation.
- [ ] dyld-compatible dynamic library loading and symbol resolution.
- [ ] CoreFoundation/Foundation-compatible runtime strategy.
- [ ] Objective-C runtime and required language runtime support.
- [ ] App bundle structure, Info.plist and resource handling.
- [ ] Graphics/windowing compatibility strategy for AppKit and Metal-dependent apps.
- [ ] Audio, media, fonts, input and other framework compatibility.
- [ ] Publish tested application-specific results and limitations.
- [ ] ARM64 kernel port and translation strategy before promising Apple Silicon-only apps.

## Phase 8 — Optional connected experiences
- [ ] End-to-end encrypted settings and theme sync.
- [ ] User-selected backup/sync destinations and self-hosted endpoint support.
- [ ] Explicitly paired local device discovery and handoff.
- [ ] Clipboard and notification relay with per-device controls.
- [ ] User-authored automation and event-driven profiles.
- [ ] Optional local assistant integration with strict permission boundaries.

## Phase 9 — Installer and release engineering
- [ ] Native installer and partition manager.
- [ ] Bootable UEFI image built from Diafragma kernel and first-party userland.
- [ ] Secure boot/signing design and key recovery.
- [ ] Reproducible builds, release manifests and checksums.
- [ ] Hardware compatibility matrix and supported-device policy.
- [ ] VM and physical-hardware release qualification.
- [ ] Recovery media and safe system update mechanism.

## Non-negotiable architecture rules
1. Diafragma boots its own kernel.
2. No Linux, XNU/macOS or BSD kernel is shipped, booted or required.
3. Linux and macOS compatibility are ABI/runtime layers over Diafragma kernel services.
4. Third-party libraries may be reused where licensed, but do not replace the kernel.
5. Compatibility is never claimed without tests.
6. Native Diafragma ABI remains first-class.
7. Essential security, privacy, accessibility and recovery features are never paywalled.
8. Optional online services are opt-in; the OS remains useful offline.
9. Every product feature must have a documented subsystem boundary, tests and recovery behavior.
