# Diafragma OS architecture

## Design goal

Diafragma is a standalone OS. Firmware and a bootloader load the Diafragma kernel; the kernel owns hardware, memory, scheduling, processes, security and system calls. Diafragma userland and desktop run directly on those kernel services. There is no Linux kernel or XNU kernel in the boot chain.

## Boot and runtime layers

1. **Firmware:** UEFI on supported x86-64 hardware.
2. **Bootloader:** Limine initially, as a boot protocol implementation rather than an OS dependency.
3. **Diafragma kernel:** Rust, freestanding, x86-64 first.
4. **Kernel subsystems:** interrupts, timers, physical/virtual memory, scheduler, process model, VFS, device model, drivers, networking and security.
5. **Native userland:** init/service manager, native syscall ABI, runtime libraries, shell, package manager and system utilities.
6. **Compatibility runtimes:** Linux ELF/syscall ABI and macOS Mach-O/Darwin API compatibility. These are compatibility layers, not guest kernels.
7. **Desktop:** first-party compositor/window server, shell, settings and native app toolkit.

## Kernel design

The current code is a monolithic freestanding kernel prototype. Keep the first architecture simple and testable rather than prematurely splitting into a microkernel. Enforce clear internal subsystem interfaces so driver isolation or user-space drivers can be explored later.

The kernel owns CPU and interrupt state, physical and virtual memory, scheduler and processes, syscall dispatch, device discovery, VFS, storage, networking and security.

## Native ABI first

Define a small, documented Diafragma ABI before adding foreign application support. It should cover process creation, threads, virtual memory, files, sockets, time, signals/events, synchronization, shared memory and graphics/audio IPC.

Compatibility layers translate foreign application expectations into these native kernel primitives. They must not require the kernel to pretend to be Linux or XNU internally.

## Linux compatibility

Linux applications commonly expect ELF, glibc/musl, Linux syscall numbers and semantics, procfs/sysfs conventions, futexes, signals, sockets and Linux-specific behavior. Diafragma must implement those contracts. Loading ELF alone is insufficient.

## macOS compatibility

macOS apps commonly expect Mach-O, dyld, Darwin system calls, Apple system frameworks, Objective-C/Swift runtimes, app bundles and platform services. A Mach-O loader alone is insufficient. Framework compatibility is a major independent project.

## Architecture support

The initial kernel target is x86-64. Linux x86-64 applications are the first realistic compatibility target. Intel macOS x86-64 applications are a later target. Apple Silicon ARM64 apps require an ARM64 Diafragma port or a carefully scoped CPU translation system; they cannot be assumed to run on x86-64.

## Reuse policy

It is reasonable to reuse licensed libraries, protocol implementations, compilers, firmware interfaces and userland components. It is not acceptable to substitute another OS kernel or package a complete foreign OS and call it Diafragma.
