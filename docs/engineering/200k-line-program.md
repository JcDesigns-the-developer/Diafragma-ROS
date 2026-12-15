# Diafragma 200K+ Engineering Program

## Target

Build Diafragma into a substantial, fully independent operating system with **at least 200,000 lines of maintained source code** across the kernel, native services, drivers, desktop, first-party applications, compatibility runtimes, SDK, tooling and tests.

The target is a scale commitment for a broad operating-system project. It is not a requirement to insert blank lines, duplicate implementations, generate meaningless wrappers or count vendored dependencies as Diafragma code. Every counted module must have a defined responsibility, tests and documentation. Generated hardware/Unicode/protocol tables may be counted separately and must be reproducible from their source data.

## Source line budget

These are planning allocations, not current measurements. Rebalance them as implementation reveals the real complexity.

| Area | Target source lines | Scope |
| --- | ---: | --- |
| Kernel core and architecture ports | 30,000 | Boot, CPU, interrupts, memory, scheduling, processes, syscalls, IPC, security |
| Device model and drivers | 32,000 | PCI, ACPI, timers, storage, USB, HID, display, audio, network, power |
| Native system services | 24,000 | VFS, filesystems, networking, service manager, accounts, permissions, update and recovery services |
| Native runtime and SDK | 16,000 | Executable loader, libc-like runtime, Rust/C ABI, development libraries |
| Desktop compositor and shell | 24,000 | Window server, rendering, input, workspaces, panel, launcher, notifications, settings |
| First-party applications | 28,000 | Files, terminal, monitor, store, backup, security, capture, archive, connect, studio, help |
| Linux compatibility | 22,000 | ELF, Linux syscall ABI, process/thread behavior, libraries, proc interfaces, GUI/audio bridges |
| macOS compatibility | 16,000 | Mach-O, Darwin ABI, dyld, Objective-C runtime, framework compatibility foundations |
| Tests, simulators and QA | 16,000 | Unit, integration, fuzz, ABI conformance, QEMU, device tests and regression suites |
| Build, installer and developer tooling | 12,000 | Build system, image assembly, package tooling, installer, diagnostics, docs tooling |
| **Total** | **220,000** | |

## Repository organization target

```text
kernel/ (arch, boot, cpu, interrupts, memory, scheduler, process, syscall, ipc, security, device, vfs, net, power)
system/ (init, services, accounts, permissions, update, recovery, logging, networking, storage)
runtime/ (native, linux, macos, loader, libraries)
desktop/ (compositor, protocol, renderer, input, shell, toolkit, settings)
apps/ (files, terminal, monitor, store, backup, security, capture, archive, connect, studio, help)
sdk/ (c, rust, headers, examples)
drivers/ (bus, storage, usb, hid, graphics, audio, network, power)
tests/ (kernel, abi, runtime, desktop, drivers, fuzz)
tools/ (xtask, image, installer, diagnostics)
```

The target layout can evolve. Do not move existing files merely to make the tree look impressive; migrate each subsystem when its ownership and interfaces are clear.

## Rules for reaching 200K

1. Build functioning vertical slices, not empty directories.
2. Each subsystem has an owner, public interface, invariants and test plan.
3. Prefer small modules with clear responsibilities over giant source files.
4. No fake implementations that return success for unsupported operations.
5. No duplicated code just to increase the count.
6. Keep generated data reproducible and identify it as generated.
7. Keep third-party dependencies and vendored code separate from Diafragma-authored LOC.
8. Track source LOC by category in CI, excluding build output, lockfiles, generated binaries and vendored dependencies.
9. Track test coverage and defect rates alongside LOC; line count is never a quality metric.
10. A feature is complete only when it builds, is tested, documented and integrated.

## Delivery milestones

### M1 — Kernel engineering foundation
- Stabilize boot, memory ownership and interrupt handling.
- Establish kernel module boundaries, logging, assertions and QEMU regression tests.
- Implement isolated address spaces, per-thread stacks, context switching and scheduling.
- Define and test the native syscall ABI.

### M2 — Native OS foundation
- Implement VFS, persistent storage, device discovery and driver lifecycle.
- Add process management, IPC, networking, permissions and service management.
- Boot a native init process and launch native user applications.

### M3 — Desktop platform
- Expose stable graphics and input services.
- Implement compositor, window protocol, toolkit and shell.
- Ship coherent first-party applications and accessibility services.

### M4 — Premium system experience
- Add secure boot, application sandboxing, encrypted storage, firewall and privacy dashboard.
- Add transactional updates, snapshots, recovery and backup/restore.
- Add hardware settings, performance tools, audio routing and local capture.

### M5 — Compatibility platforms
- Establish Linux x86-64 compatibility with conformance tests and a public app matrix.
- Establish Intel macOS compatibility foundations and a documented framework coverage matrix.
- Pursue ARM64 as a separate architecture milestone.

### M6 — Release quality
- Installer, recovery media, reproducible builds, signed packages and supported hardware matrix.
- Performance, reliability, security and accessibility qualification.
- Stable release process and developer documentation.

## Current reality

The current repository is an early experimental x86-64 Rust kernel with a small framebuffer desktop prototype, RAM filesystem and experimental syscall/ring-3 path. It is nowhere near 200,000 lines or a production OS today. This program establishes the engineering scale and delivery structure required to grow it into one without confusing code volume with capability.