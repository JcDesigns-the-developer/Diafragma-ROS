# Kernel subsystem boundaries

Use a modular monolithic kernel for the first supported architecture: x86-64. Keep kernel subsystems in one privileged address space initially, but enforce explicit interfaces and ownership. This avoids premature microkernel complexity while leaving room to move selected drivers or services into user space later.

The kernel is Diafragma-native, not a Linux compatibility kernel.

## Kernel responsibilities

- CPU initialization, exceptions, interrupts, timers and per-CPU state.
- Physical memory, virtual address spaces, mappings and page permissions.
- Threads, processes, scheduling, context switching and lifecycle.
- Syscall entry, validation, dispatch and ABI versioning.
- Synchronization and IPC.
- Device discovery, driver lifecycle and DMA/IOMMU policy.
- VFS, file descriptors, filesystems, network interfaces and sockets.
- Security identities, permissions, capabilities and isolation.

## Target source layout

This is a target organization, not a claim that these modules already exist.

```text
kernel/
  arch/x86_64/{boot,cpu,interrupts,context,syscall,paging}/
  core/{panic,log,time,sync}/
  mm/{phys,virt,heap,address_space}/
  task/{thread,process,scheduler}/
  ipc/ syscall/ device/{bus,driver,dma}/ fs/{vfs,ramfs}/ net/ security/
```

Keep architecture-specific code behind narrow interfaces. A future ARM64 port should implement the same architecture contracts rather than fork the whole kernel.

## Critical contracts

### Memory
- Every process owns an address space with explicit user/kernel permissions.
- User pointers are never trusted. Copy-in/copy-out helpers validate complete ranges and handle faults safely.
- Physical frame ownership is tracked; a frame is freed only when no mapping or subsystem owns it.
- User mappings are not executable by default; writable and executable mappings are separated.
- Kernel stacks are per-thread and guarded where supported.

### Scheduling and processes
- Threads are schedulable units; processes own resources and address spaces.
- Context switching is architecture-specific; scheduler policy is architecture-independent.
- Blocking uses wait queues, not busy loops.
- Interrupt handlers do minimal work and defer non-urgent work.
- Exit, wait/reap and resource cleanup have explicit lifecycle states.

### Syscalls
- Define a versioned native Diafragma ABI before foreign ABIs.
- Document syscall identifiers, argument widths, error conventions and structure layouts.
- Validate user memory and copy data into kernel-owned buffers before acting.
- Keep foreign syscall semantics inside compatibility subsystems.

### VFS and storage
- File descriptors refer to kernel-managed open-file objects, not raw pointers.
- VFS defines path lookup, mount namespaces, file operations, permissions and metadata.
- RAMFS is a bring-up filesystem, not the persistent storage design.
- Persistent storage must define flush, error and recovery behavior.

### Drivers and graphics
- Device discovery is separate from driver binding; DMA mappings are explicit.
- Interrupt work is bounded and synchronized.
- The kernel provides graphics/input device interfaces; the compositor runs in user space.
- Framebuffer rendering remains an early boot/debug fallback.

## Compatibility architecture

Linux and macOS compatibility runtimes are user-space subsystems backed by native kernel primitives. Their loaders, syscall dispatch, libraries and framework implementations remain distinct from the native ABI. Foreign ABI assumptions must not leak into core kernel structures.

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

The prototype contains useful bring-up experiments, but its ring-3 path, page-table manipulation, syscall stack handling and RAMFS are not production interfaces. Refactor and test them before building higher-level services on them.
