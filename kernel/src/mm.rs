//! Physical frame allocator.
//!
//! The allocator manages the first 4 GiB of physical memory in 4 KiB frames.
//! Firmware, bootloader, kernel, and device memory begin reserved. Only usable
//! ranges supplied by Limine are released into the allocator.

use crate::sync::SpinLock;

pub const FRAME: u64 = 0x1000;
const MAX_FRAMES: usize = 1 << 20;
const BITMAP_BYTES: usize = MAX_FRAMES / 8;
const LOW_MEMORY_LIMIT: u64 = 0x10_0000;

struct FrameAllocator {
    bitmap: [u8; BITMAP_BYTES],
    total: u64,
    free: u64,
    hint: usize,
}

impl FrameAllocator {
    const fn new() -> Self {
        Self {
            bitmap: [0; BITMAP_BYTES],
            total: 0,
            free: 0,
            hint: 1,
        }
    }

    fn reset(&mut self) {
        self.bitmap.fill(0xFF);
        self.total = 0;
        self.free = 0;
        self.hint = 1;
    }

    #[inline]
    fn is_used(&self, index: usize) -> bool {
        (self.bitmap[index / 8] & (1 << (index % 8))) != 0
    }

    #[inline]
    fn mark_used(&mut self, index: usize) {
        self.bitmap[index / 8] |= 1 << (index % 8);
    }

    #[inline]
    fn mark_free(&mut self, index: usize) {
        self.bitmap[index / 8] &= !(1 << (index % 8));
    }

    fn release_range(&mut self, base: u64, len: u64) {
        let Some(raw_end) = base.checked_add(len) else {
            return;
        };

        let Some(rounded_start) = base.checked_add(FRAME - 1) else {
            return;
        };

        let start = (rounded_start & !(FRAME - 1)).max(LOW_MEMORY_LIMIT);
        let end = raw_end & !(FRAME - 1);
        if start >= end {
            return;
        }

        let mut address = start;
        while address < end {
            let index = (address / FRAME) as usize;
            if index == 0 || index >= MAX_FRAMES {
                break;
            }

            if self.is_used(index) {
                self.mark_free(index);
                self.free = self.free.saturating_add(1);
            }

            address += FRAME;
        }
    }

    fn allocate(&mut self) -> Option<u64> {
        if self.free == 0 {
            return None;
        }

        let mut index = self.hint.max(1);
        for _ in 0..MAX_FRAMES {
            if index >= MAX_FRAMES {
                index = 1;
            }

            if !self.is_used(index) {
                self.mark_used(index);
                self.free -= 1;
                self.hint = index + 1;
                return Some(index as u64 * FRAME);
            }

            index += 1;
        }

        // Keep accounting conservative if the bitmap and counters disagree.
        self.free = 0;
        None
    }

    fn release(&mut self, physical_address: u64) {
        if physical_address == 0
            || physical_address % FRAME != 0
            || physical_address / FRAME >= MAX_FRAMES as u64
        {
            return;
        }

        let index = (physical_address / FRAME) as usize;
        if self.is_used(index) {
            self.mark_free(index);
            self.free = self.free.saturating_add(1);
            self.hint = self.hint.min(index);
        }
    }
}

static FRAME_ALLOCATOR: SpinLock<FrameAllocator> = SpinLock::new(FrameAllocator::new());

#[inline]
fn hhdm() -> u64 {
    crate::limine::hhdm().unwrap_or(0)
}

/// Clear a physical frame through the Limine HHDM mapping.
///
/// The caller must only pass a frame that it has exclusively allocated.
fn zero_frame(physical_address: u64) {
    let virtual_address = hhdm().saturating_add(physical_address) as *mut u64;
    // SAFETY: the allocator only returns usable physical frames and Limine's
    // HHDM maps physical memory into the kernel's address space.
    unsafe {
        for offset in 0..(FRAME / core::mem::size_of::<u64>() as u64) as usize {
            core::ptr::write_volatile(virtual_address.add(offset), 0);
        }
    }
}

/// Initialize the frame bitmap from the bootloader memory map.
pub fn init() {
    {
        let mut allocator = FRAME_ALLOCATOR.lock();
        allocator.reset();
    }

    let Some(response) = crate::limine::memmap() else {
        crate::serial::ser_puts("mm: Limine memory map unavailable; allocator disabled\n");
        return;
    };

    let mut allocator = FRAME_ALLOCATOR.lock();
    let mut entry_index = 0_u64;

    while entry_index < response.count {
        // SAFETY: the response and entries are supplied by Limine and remain
        // valid for the lifetime of the booted kernel.
        let entry_pointer = unsafe { *response.entries.add(entry_index as usize) };
        if !entry_pointer.is_null() {
            let entry = unsafe { &*entry_pointer };
            if entry.typ == 0 {
                allocator.release_range(entry.base, entry.len);
            }
        }
        entry_index += 1;
    }

    allocator.total = allocator.free;
    crate::serial::ser_puts("mm: physical frame allocator initialized\n");
}

/// Allocate one zero-filled 4 KiB physical frame.
///
/// Returns its physical address, or None when no managed frame is available.
pub fn alloc_frame() -> Option<u64> {
    // Reserve the frame while holding the lock, then clear it after releasing
    // the lock so a slow memory clear does not stall other allocator users.
    let physical_address = FRAME_ALLOCATOR.lock().allocate()?;
    zero_frame(physical_address);
    Some(physical_address)
}

/// Return a previously allocated physical frame to the allocator.
///
/// Invalid, unaligned, reserved, and already-free addresses are ignored.
pub fn free_frame(physical_address: u64) {
    FRAME_ALLOCATOR.lock().release(physical_address);
}

/// Return (total_frames, free_frames) for the managed physical memory.
pub fn stats() -> (u64, u64) {
    let allocator = FRAME_ALLOCATOR.lock();
    (allocator.total, allocator.free)
}
