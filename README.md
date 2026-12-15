# Diafragma OS

**Diafragma is an independent operating system with its own kernel, system services, desktop and application runtime.**

It is not a Linux distribution, BSD distribution, macOS derivative or desktop environment installed over another OS. The kernel is developed in this repository in Rust. Linux and macOS application support are compatibility goals implemented above the Diafragma kernel.

## Project direction

- **Own kernel:** continue and evolve the existing freestanding Rust x86-64 kernel in `kernel/`. No Linux kernel, XNU kernel, BSD kernel or other host kernel is part of the operating system.
- **Own userland:** build Diafragma's process manager, system-call ABI, service manager, VFS, libraries, package format, login/session system and system utilities.
- **Linux application compatibility:** implement a Linux userspace compatibility environment: ELF loading, Linux syscall translation, Linux process/thread behavior, signals, memory mapping, file descriptors, sockets, futexes, procfs-like interfaces and the expected userspace ABI.
- **macOS application compatibility:** implement a Mach-O loader and a Darwin API compatibility runtime. This is a separate, much larger effort involving system calls, libraries, frameworks, Objective-C runtime behavior, graphics, media and application services.
- **First-party desktop:** build a native Diafragma desktop with a clean, keyboard-first, Hyprland-inspired workflow. It is not Hyprland and does not depend on it.
- **Native applications:** provide a stable Diafragma SDK and app format so software can target the OS directly instead of relying on compatibility layers.

## Important compatibility promise

The long-term goal is broad compatibility with Linux and macOS applications, but no new OS can honestly promise that every application will work. Compatibility depends on CPU architecture, undocumented behavior, proprietary frameworks, drivers, DRM, code signing, services and application-specific assumptions. Linux and macOS compatibility will be measured with explicit test suites and a published compatibility matrix. No Linux or macOS kernel will be bundled or booted.

The first target is x86-64. Apple Silicon/ARM64 macOS applications require a later ARM64 port or a CPU translation strategy; they will not run natively on an x86-64-only build.

## Current kernel status

The existing kernel is an early experimental x86-64 Rust kernel booted through Limine. It already contains low-level foundations such as GDT/IDT setup, paging and frame allocation work, PS/2 input, framebuffer graphics, a small RAM filesystem, a syscall entry path and a basic ring-3 test path. It is not yet a general-purpose operating system: scheduling, robust user processes, a complete virtual memory manager, storage drivers, networking, a mature VFS, security boundaries and application runtimes remain major work.

## Development

The current repository is a freestanding Rust workspace. Use the pinned Rust toolchain and x86-64 bare-metal target:

```sh
rustup toolchain install stable
rustup target add x86_64-unknown-none
cargo xtask build
```

ISO generation currently expects Limine and xorriso to be installed and available at the paths used by `xtask`:

```sh
cargo xtask iso
```

The generated image is an early kernel development image, not an installable daily-use operating system.

## Architecture documents

- [Kernel and system architecture](docs/architecture/overview.md)
- [Kernel subsystem boundaries](docs/architecture/kernel-boundaries.md)
- [Quiet Motion desktop design language](docs/design/quiet-motion.md)
- [Premium experience and feature vision](docs/product/premium-experience.md)
- [200K+ engineering program](docs/engineering/200k-line-program.md)
- [Linux application compatibility](docs/compatibility/linux.md)
- [macOS application compatibility](docs/compatibility/macos.md)
- [Desktop direction](desktop/README.md)
- [Development roadmap](todo.md)

## License and third-party software

Diafragma's kernel and first-party components will have their own clearly stated licenses. Optional compatibility runtimes and libraries may use third-party open-source projects, each retaining its original license. Using a library or protocol implementation does not mean using another operating system's kernel.
