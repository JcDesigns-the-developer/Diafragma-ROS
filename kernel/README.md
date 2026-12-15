# Diafragma kernel

This directory is the actual Diafragma kernel. It is a freestanding Rust x86-64 kernel loaded through Limine. It is not a Linux kernel, a Linux fork or a wrapper around another OS.

## Current implemented foundations

The current source includes:
- Limine boot requests and entry point.
- GDT and IDT setup.
- Early paging inspection and page-table manipulation.
- Physical frame allocator foundation, protected by the kernel spin lock.
- Allocation-free synchronization primitives: regular spin locks and IRQ-save guards.
- PIT channel 0 timer at 100 Hz, timer IRQ0 routing, monotonic ticks, uptime, and interrupt-driven sleep.
- A fixed 1 MiB kernel heap with 16-byte aligned first-fit allocation, boundary-tag splitting, and adjacent-block coalescing.
- Boot CPU identification and CPUID feature discovery (APIC, x2APIC, NX, SYSCALL, SMEP/SMAP, SSE/AVX, invariant TSC, and related capabilities), exposed through a native `cpu` command.
- PCI Configuration Mechanism #1 enumeration across all 256 buses, with a bounded device registry, class/BAR discovery, serialized config-space transactions, and a native `pci` / `lspci` inspection command.
- PS/2 keyboard input with separate kernel/user raw queues protected by IRQ-save locks, overflow counters, and queue diagnostics.
- Framebuffer text and graphics primitives.
- Small in-memory filesystem.
- A serialized, bounded RAM filesystem with per-descriptor offsets, page-backed file contents, and live usage statistics.
- Native VFS path canonicalization, root mount namespace, mount resolution, and file-operation routing over the RAMFS backend.
- Serialized COM1 logging so concurrent kernel messages do not interleave.
- Experimental SYSCALL/SYSRET entry and dispatch.
- Experimental ring-3 user code and user page marking.
- A basic kernel-owned command path.

The current diagnostic command path exposes `cpu`, `pci`/`lspci`, `uptime`, `heap`, `fs`, `input`, and `mounts`, alongside the existing memory and RAMFS commands. These are kernel diagnostics, not a finished user-facing shell.

These are early kernel experiments. CPU feature detection is informational only; optional features are not enabled until their architectural state is managed. PCI discovery does not yet claim devices or start drivers. These foundations do not yet constitute a secure or general-purpose process environment.

## Synchronization contract

The sync::SpinLock<T> primitive provides mutual exclusion between CPUs without requiring a heap or scheduler. Its guard releases the lock through RAII and uses acquire/release memory ordering. The ordinary lock() method does not mask interrupts; lock_irqsave() disables local interrupts before acquisition and restores the previous IF state when its guard is dropped.

Neither mode provides priority inheritance or recursive acquisition. Keep critical sections short and never hold a spin lock while waiting for hardware or performing slow I/O. Use IRQ-save locking whenever an interrupt handler can touch the same data. The physical frame allocator, PS/2 queues, and serial console use IRQ-save guards. The RAM filesystem uses a regular spin lock because it is not accessed from interrupt context.

The physical frame allocator serializes bitmap and counter updates without allowing a local interrupt to deadlock on the allocator. Frame clearing occurs after the allocator lock is released.

PCI support currently performs safe bounded enumeration and records BAR values; it does not yet claim devices, size BARs, configure bus mastering, or provide device drivers. The PIT timebase is currently a 100 Hz early-boot clock. It exposes monotonic ticks, millisecond uptime, and a sleep primitive for ordinary interrupt-enabled kernel context. It is not a high-resolution clock or a scheduler tick switch yet. The 1 MiB heap is an explicit allocation API, not a Rust global allocator; it is intended to provide early kernel allocations while virtual memory is developed.

## Immediate engineering priorities
1. Define global lock ordering and add per-CPU interrupt state before SMP bring-up.
2. Audit syscall entry/exit, register preservation, user-pointer validation and privilege transitions.
3. Implement real per-process address spaces, safe page-table ownership, and guarded user-copy routines.
4. Implement preemptible scheduling, context switching, thread lifecycle and wait queues.
5. Grow the fixed early heap into a virtual-memory-backed kernel allocator.
6. Replace the flat test RAM filesystem with a VFS, mount model and persistent storage.
7. Turn PCI enumeration into a device/driver model with safe BAR ownership and DMA APIs.
8. Add a native user ABI and a minimal first-party userspace.
9. Only after the native ABI stabilizes, implement Linux and Darwin compatibility layers.

## Kernel policy

The kernel must remain independently buildable and bootable. Compatibility code must call native kernel services through explicit translation boundaries. No Linux/XNU kernel source, modules or guest kernel may be required to run Diafragma.
