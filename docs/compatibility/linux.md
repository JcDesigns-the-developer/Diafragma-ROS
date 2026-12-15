# Linux application compatibility

Linux compatibility means running Linux applications directly on Diafragma's own kernel. It does not mean booting a Linux kernel, using a Linux VM, or installing a Linux distribution underneath Diafragma.

## Required components
- ELF64 executable loader and Linux process initialization conventions.
- Linux syscall ABI translation to Diafragma kernel operations.
- Thread creation and lifecycle semantics, including clone behavior.
- Signals, TLS, futexes and robust synchronization semantics.
- mmap/mprotect/munmap and shared memory semantics.
- File descriptors, pipes, poll/epoll, eventfd and timerfd behavior.
- Linux socket API and networking behavior.
- procfs/sysfs/dev conventions expected by common applications.
- glibc and musl dynamic loader compatibility, including TLS and symbol/version behavior.
- Linux-compatible display/audio integration for GUI applications.
- Container-related interfaces only after core process and security primitives mature.

## Implementation rule

Do not implement a Linux syscall by copying a numeric syscall ID into an unrelated Diafragma function. Define a translation layer that validates foreign arguments, translates structures and flags, applies Linux-compatible error behavior, then calls the native kernel service.

Foreign pointers must be validated and copied safely. ABI structures need exact widths, alignment and versioned layouts. Compatibility tests must include success, failure, interruption, concurrency and edge cases.

## Staged application targets
1. Static x86-64 ELF command-line programs.
2. Small dynamically linked CLI programs using musl.
3. glibc CLI programs and common language runtimes.
4. Developer tools and services.
5. GUI applications.
6. Complex desktop software and games.

## Scope

Universal compatibility is a long-term goal, not a promise that every binary will run. Kernel modules, eBPF, Linux-specific drivers, container assumptions, DRM, proprietary anti-cheat, undocumented syscalls and hardware-specific interfaces may require separate support or remain incompatible. Maintain an application test matrix.
