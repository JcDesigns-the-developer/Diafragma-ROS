# Diafragma kernel

This directory is the actual Diafragma kernel. It is a freestanding Rust x86-64 kernel loaded through Limine. It is not a Linux kernel, a Linux fork or a wrapper around another OS.

## Current implemented foundations

The current source includes:
- Limine boot requests and entry point.
- GDT and IDT setup.
- Early paging inspection and page-table manipulation.
- Physical frame allocator foundation.
- PS/2 keyboard input.
- Framebuffer text and graphics primitives.
- Small in-memory filesystem.
- Experimental SYSCALL/SYSRET entry and dispatch.
- Experimental ring-3 user code and user page marking.
- A basic kernel-owned command path.

These are early kernel experiments. They do not yet constitute a secure or general-purpose process environment.

## Immediate engineering priorities
1. Audit syscall entry/exit, register preservation, user-pointer validation and privilege transitions.
2. Implement real per-process address spaces and safe page-table ownership.
3. Implement preemptible scheduling, context switching, thread lifecycle and wait queues.
4. Implement a robust kernel heap and physical/virtual memory allocators.
5. Replace the test RAM filesystem with a VFS and persistent storage drivers.
6. Implement PCI enumeration and a consistent device/driver model.
7. Add a native user ABI and a minimal first-party userspace.
8. Only after the native ABI stabilizes, implement Linux and Darwin compatibility layers.

## Kernel policy

The kernel must remain independently buildable and bootable. Compatibility code must call native kernel services through explicit translation boundaries. No Linux/XNU kernel source, modules or guest kernel may be required to run Diafragma.
