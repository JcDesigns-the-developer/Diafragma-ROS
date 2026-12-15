# Kernel subsystem boundaries

## Initial architecture decision

Use a **modular monolithic kernel** for the first supported architecture: x86-64. Keep kernel subsystems in one privileged address space initially, but enforce explicit interfaces and ownership. This avoids premature microkernel complexity while leaving room to move selected drivers or services into user space later.

The kernel is not a Linux compatibility kernel. Its internal interfaces and data structures are Diafragma-native.

## Kernel responsibilities

The kernel owns:
- CPU initialization, exceptions, interrupts, timers and per-CPU state.
- Physical memory, virtual address spaces, mappings and page permissions.
- Threads, processes, scheduling, context switching and lifecycle.
- Syscall entry, validation, dispatch and ABI versioning.
- Synchronization primitives and kernel/user IPC.
- Device discovery, driver lifecycle and DMA/IOMMU policy.
- VFS core, file descriptor objects and filesystem interfaces.
- Network packet interfaces and socket primitives.
- Security identities, permissions, capabilities and isolation boundaries.

## Proposed source layout

This is a target organization, not a claim that all modules already exist.

```text
kernel/
  arch/
    x86_64/
      boot/
      cpu/
      interrupts/
      context/
      syscall/
      paging/
  core/
    panic/
    log/
    time/
    sync/
  mm/
    phys/
    virt/
    heap/
    address_space/
  task/
    thread/
    process/
    scheduler/
  ipc/
  syscall/
  device/
    bus/
    driver/
    dma/
  fs/
    vfs/
    ramfs/
  net/
  security/
```

Keep architecture-specific code behind narrow interfaces. The first target is x86-64; a future ARM64 port should implement the same architecture contracts rather than fork the whole kernel.

## Critical design contracts

### Memory
- Every process owns an address space with explicit user/kernel permissions.
- Kernel code never trusts a user pointer. Copy-in/copy-out helpers validate the complete range and handle faults safely.
- Physical frame ownership is tracked; freeing a frame requires proof that no mapping or subsystem still owns it.
- User mappings are not executable by default. Writable and executable mappings are separated unless a controlled policy allows otherwise.
- Kernel stacks are per-thread and guarded where supported.

### Scheduling and processes
- A thread is the schedulable execution unit; a process owns resources and an address space.
- Context switching is architecture-specific; scheduler policy is architecture-independent.
- Blocking operations use wait queues and wake-up conditions, not busy loops.
- Interrupt handlers do minimal work and defer non-urgent work to schedulable context.
- Process exit, thread exit, wait/reap and resource cleanup have explicit lifecycle states.

### Syscalls
- Define a versioned native Diafragma ABI before implementing foreign ABIs.
- Syscalls use stable numeric identifiers, documented argument widths, error conventions and structure layouts.
- Validate user memory and copy data into kernel-owned buffers before acting on it.
- Keep foreign syscall numbers and semantics inside compatibility subsystems; never make them the native kernel ABI.

### VFS and storage
- File descriptors refer to kernel-managed open-file objects, not raw pointers.
- VFS defines path lookup, mount namespaces, file operations, permissions and metadata.
- RAMFS is a bring-up filesystem, not the persistent storage design.
- Persistent filesystem and block drivers must support error reporting, flush semantics and recovery strategy.

### Drivers
- Device discovery is separate from driver binding.
- Drivers declare resources and capabilities; DMA mappings are explicit.
- Interrupt work is bounded and synchronized.
- Hardware access is not exposed directly to untrusted applications.

### Graphics and input
- The kernel provides device and memory interfaces; the desktop compositor runs in user space.
- Keep framebuffer rendering as an early boot/debug fallback.
- Define a stable display/input service boundary before building the full desktop.
- A compositor must not require Linux graphics APIs or a Wayland server.

## Compatibility architecture

Linux and macOS compatibility runtimes are user-space subsystems backed by native kernel primitives. Their loaders, syscall dispatch, libraries and framework implementations remain distinct from the native ABI.

The compatibility layer must not leak foreign ABI assumptions into core kernel structures. Where semantics differ, translate at the boundary and document unsupported behavior.

## First implementation sequence

1. Stabilize boot and memory-map ownership; add serial/QEMU smoke tests.
2. Define architecture interfaces and kernel logging/panic diagnostics.
3. Replace experimental ring-3 entry with a tested user address-space abstraction.
4. Implement per-thread kernel stacks and context switching.
5. Implement a preemptible scheduler, timer source, wait queues and thread lifecycle.
6. Implement process/address-space lifecycle and safe user-copy primitives.
7. Define the native syscall ABI and minimal user runtime.
8. Build VFS and block-device interfaces before persistent storage.
9. Add device model, PCI enumeration and storage/input drivers.
10. Expose graphics and input services to the user-space compositor.

## Current-code caution

The existing prototype contains useful bring-up experiments, but it is not yet safe to treat its current ring-3 path, page-table manipulation, syscall stack handling or RAMFS as production interfaces. Refactor behind tests before building higher-level services on them.
