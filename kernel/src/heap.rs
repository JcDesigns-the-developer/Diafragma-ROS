//! Fixed-capacity kernel heap.
//!
//! This first heap is a statically reserved 1 MiB arena. It provides aligned,
//! first-fit allocation with boundary-tag coalescing and no dependency on the
//! physical frame allocator. It is deliberately not installed as Rust's global
//! allocator yet; callers use the explicit alloc/dealloc API until the virtual
//! memory subsystem can provide growable kernel heap regions.

use core::mem::size_of;
use core::ptr::NonNull;

use crate::sync::SpinLock;

const HEAP_BYTES: usize = 1024 * 1024;
const ALIGN: usize = 16;
const MIN_PAYLOAD: usize = ALIGN;

#[repr(C, align(16))]
struct Block {
    size: usize,
    previous_size: usize,
    free: bool,
    _padding: [u8; 7],
}

const HEADER_SIZE: usize = size_of::<Block>();

#[repr(align(4096))]
struct HeapStorage([u8; HEAP_BYTES]);

static mut STORAGE: HeapStorage = HeapStorage([0; HEAP_BYTES]);

struct HeapState {
    base: usize,
    end: usize,
    initialized: bool,
}

impl HeapState {
    const fn new() -> Self {
        Self {
            base: 0,
            end: 0,
            initialized: false,
        }
    }
}

static HEAP: SpinLock<HeapState> = SpinLock::new(HeapState::new());

/// Snapshot of kernel heap usage.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct HeapStats {
    pub capacity: usize,
    pub used: usize,
    pub free: usize,
    pub largest_free: usize,
    pub allocations: usize,
}

/// Initialize the 1 MiB kernel heap arena.
///
/// Safe to call once during early boot. Reinitialization is rejected.
pub fn init() -> bool {
    let mut state = HEAP.lock_irqsave();
    if state.initialized {
        return false;
    }

    // SAFETY: STORAGE is a unique static arena and initialization runs before
    // the heap is made available to other kernel subsystems.
    let base = unsafe { core::ptr::addr_of_mut!(STORAGE.0).cast::<u8>() as usize };
    let end = base + HEAP_BYTES;
    let first = base as *mut Block;

    // SAFETY: base is page-aligned, the arena is large enough for a header,
    // and this is the first initialization of this storage.
    unsafe {
        first.write(Block {
            size: HEAP_BYTES,
            previous_size: 0,
            free: true,
            _padding: [0; 7],
        });
    }

    state.base = base;
    state.end = end;
    state.initialized = true;
    true
}

/// Allocate size bytes with 16-byte alignment.
///
/// Returns None before initialization, for zero-sized requests, on overflow,
/// or when the arena has no suitable free block.
pub fn alloc(size: usize) -> Option<NonNull<u8>> {
    if size == 0 {
        return None;
    }

    let payload = size.checked_add(ALIGN - 1)? & !(ALIGN - 1);
    let needed = HEADER_SIZE.checked_add(payload)?;
    let mut state = HEAP.lock_irqsave();
    if !state.initialized {
        return None;
    }

    let mut cursor = state.base;
    while cursor < state.end {
        let block = cursor as *mut Block;

        // SAFETY: cursor advances only through validated blocks in STORAGE.
        let (block_size, is_free) = unsafe { ((*block).size, (*block).free) };
        if block_size < HEADER_SIZE || cursor.checked_add(block_size)? > state.end {
            return None;
        }

        if is_free && block_size >= needed {
            let remainder = block_size - needed;
            let allocated_size = if remainder >= HEADER_SIZE + MIN_PAYLOAD {
                needed
            } else {
                block_size
            };

            // SAFETY: the selected block and optional split remainder are
            // wholly inside the arena and correctly aligned.
            unsafe {
                (*block).size = allocated_size;
                (*block).free = false;

                if allocated_size < block_size {
                    let split_address = cursor + allocated_size;
                    let split = split_address as *mut Block;
                    split.write(Block {
                        size: block_size - allocated_size,
                        previous_size: allocated_size,
                        free: true,
                        _padding: [0; 7],
                    });

                    let after_split = split_address + (*split).size;
                    if after_split < state.end {
                        (*(after_split as *mut Block)).previous_size = (*split).size;
                    }
                } else {
                    let next = cursor + allocated_size;
                    if next < state.end {
                        (*(next as *mut Block)).previous_size = allocated_size;
                    }
                }

                let pointer = (cursor + HEADER_SIZE) as *mut u8;
                return NonNull::new(pointer);
            }
        }

        cursor += block_size;
    }

    None
}

/// Free a pointer returned by alloc.
///
/// Invalid pointers, pointers outside the arena, and duplicate frees are
/// ignored. Passing an arbitrary pointer is still a caller contract violation;
/// this check is defensive, not a replacement for ownership.
pub unsafe fn dealloc(pointer: NonNull<u8>) {
    let mut state = HEAP.lock_irqsave();
    if !state.initialized {
        return;
    }

    let payload_address = pointer.as_ptr() as usize;
    if payload_address < state.base + HEADER_SIZE || payload_address >= state.end {
        return;
    }

    let block_address = payload_address - HEADER_SIZE;
    if block_address < state.base || block_address % ALIGN != 0 {
        return;
    }

    let block = block_address as *mut Block;

    // SAFETY: the address lies inside STORAGE and is aligned. Validate all
    // metadata before using it to navigate neighboring blocks.
    unsafe {
        let size = (*block).size;
        if (*block).free
            || size < HEADER_SIZE
            || block_address.checked_add(size).is_none()
            || block_address + size > state.end
        {
            return;
        }

        (*block).free = true;

        // Coalesce with the next physical block.
        let next_address = block_address + (*block).size;
        if next_address < state.end {
            let next = next_address as *mut Block;
            if (*next).size >= HEADER_SIZE
                && next_address.checked_add((*next).size).is_some()
                && next_address + (*next).size <= state.end
                && (*next).free
            {
                (*block).size += (*next).size;
                let after = block_address + (*block).size;
                if after < state.end {
                    (*(after as *mut Block)).previous_size = (*block).size;
                }
            }
        }

        // Coalesce with the previous physical block.
        let previous_size = (*block).previous_size;
        if previous_size != 0 && previous_size <= block_address - state.base {
            let previous_address = block_address - previous_size;
            let previous = previous_address as *mut Block;
            if (*previous).free && (*previous).size == previous_size {
                (*previous).size += (*block).size;
                let after = previous_address + (*previous).size;
                if after < state.end {
                    (*(after as *mut Block)).previous_size = (*previous).size;
                }
            }
        }
    }
}

/// Return a consistent snapshot of heap capacity and fragmentation.
pub fn stats() -> Option<HeapStats> {
    let state = HEAP.lock_irqsave();
    if !state.initialized {
        return None;
    }

    let mut cursor = state.base;
    let mut used = 0usize;
    let mut free = 0usize;
    let mut largest_free = 0usize;
    let mut allocations = 0usize;

    while cursor < state.end {
        let block = cursor as *const Block;

        // SAFETY: cursor traverses validated block boundaries in the arena.
        let (size, is_free) = unsafe { ((*block).size, (*block).free) };
        if size < HEADER_SIZE || cursor.checked_add(size)? > state.end {
            return None;
        }

        let payload_size = size - HEADER_SIZE;
        if is_free {
            free = free.saturating_add(payload_size);
            largest_free = largest_free.max(payload_size);
        } else {
            used = used.saturating_add(payload_size);
            allocations = allocations.saturating_add(1);
        }
        cursor += size;
    }

    Some(HeapStats {
        capacity: state.end - state.base,
        used,
        free,
        largest_free,
        allocations,
    })
}


/// Exercise splitting, alignment, writes, frees, and full coalescing.
///
/// Intended for early boot diagnostics. It returns false on any allocator
/// invariant failure and leaves the arena in its original empty state.
pub fn self_test() -> bool {
    let Some(before) = stats() else {
        return false;
    };

    let Some(a) = alloc(1) else {
        return false;
    };
    let Some(b) = alloc(64) else {
        unsafe { dealloc(a); }
        return false;
    };
    let Some(c) = alloc(4097) else {
        unsafe {
            dealloc(b);
            dealloc(a);
        }
        return false;
    };

    let aligned = (a.as_ptr() as usize) % ALIGN == 0
        && (b.as_ptr() as usize) % ALIGN == 0
        && (c.as_ptr() as usize) % ALIGN == 0
        && a != b
        && b != c
        && a != c;

    // SAFETY: each pointer is a distinct live allocation of the requested
    // size and is exclusively owned by this test.
    unsafe {
        a.as_ptr().write(0xA5);
        core::ptr::write_bytes(b.as_ptr(), 0x5A, 64);
        core::ptr::write_bytes(c.as_ptr(), 0xC3, 4097);
    }

    // SAFETY: verify only bytes within the corresponding live allocations.
    let contents_ok = unsafe {
        a.as_ptr().read() == 0xA5
            && (0..64).all(|i| b.as_ptr().add(i).read() == 0x5A)
            && (0..4097).all(|i| c.as_ptr().add(i).read() == 0xC3)
    };

    // Deliberately free out of allocation order to exercise both directions
    // of adjacent-block coalescing.
    unsafe {
        dealloc(b);
        dealloc(a);
        dealloc(c);
    }

    let Some(after) = stats() else {
        return false;
    };

    aligned
        && contents_ok
        && after.used == before.used
        && after.allocations == before.allocations
        && after.largest_free == before.largest_free
}
