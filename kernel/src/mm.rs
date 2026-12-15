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
    /// One means unavailable or currently allocated; zero means free.
    bitmap: [u8; BITMAP_BYTES],
    /// One means the frame belongs to a usable range reported by Limine.
    /// This prevents free_frame from releasing reserved firmware/device RAM.
    managed: [u8; BITMAP_BYTES],
    total: u64,
    free: u64,
    hint: usize,
}

impl FrameAllocator {
    const fn new() -> Self {
        Self {
            bitmap: [0; BITMAP_BYTES],
            managed: [0; BITMAP_BYTES],
            total: 0,
            free: 0,
            hint: 1,
        }
    }

    fn reset(&mut self) {
        self.bitmap.fill(0xFF);
        self.managed.fill(0);
        self.total = 0;
        self.free = 0;
        self.hint = 1;
    }

    #[inline]
    fn is_used(&self, index: usize) -> bool {
        (self.bitmap[index / 8] & (1 << (index % 8))) != 0
    }

    #[inline]
    fn is_managed(&self, index: usize) -> bool {
        (self.managed[index / 8] & (1 << (index % 8))) != 0
    }

    #[inline]
    fn mark_used(&mut self, index: usize) {
        self.bitmap[index / 8] |= 1 << (index % 8);
    }

    #[inline]
    fn mark_free(&mut self, index: usize) {
        self.bitmap[index / 8] &= !(1 << (index % 8));
    }

    #[inline]
    fn mark_managed(&mut self, index: usize) {
        self.managed[index / 8] |= 1 << (index % 8);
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

            self.mark_managed(index);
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
        if self.is_managed(index) && self.is_used(index) {
            self.mark_free(index);
            self.free = self.free.saturating_add(1);
            self.hint = self.hint.min(index);
        }
    }
}

static FRAME_ALLOCATOR: SpinLock<FrameAllocator> = SpinLock::new(FrameAllocator::new());

/// Clear a physical frame through the Limine HHDM mapping.
///
/// Returns false when no valid direct-map address is available.
fn zero_frame(physical_address: u64) -> bool {
    let Some(virtual_address) = crate::limine::hhdm()
        .and_then(|base| base.checked_add(physical_address))
    else {
        return false;
    };

    if virtual_address % core::mem::align_of::<u64>() as u64 != 0 {
        return false;
    }

    let pointer = virtual_address as *mut u64;
    // SAFETY: the caller owns this frame and the Limine HHDM maps it into the
    // kernel address space. The address and alignment were checked above.
    unsafe {
        for offset in 0..(FRAME / core::mem::size_of::<u64>() as u64) as usize {
            core::ptr::write_volatile(pointer.add(offset), 0);
        }
    }
    true
}

/// Initialize the frame bitmap from the bootloader memory map.
pub fn init() {
    {
        let mut allocator = FRAME_ALLOCATOR.lock_irqsave();
        allocator.reset();
    }

    let Some(response) = crate::limine::memmap() else {
        crate::serial::ser_puts("mm: Limine memory map unavailable; allocator disabled\n");
        return;
    };

    let mut allocator = FRAME_ALLOCATOR.lock_irqsave();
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
    drop(allocator);
    crate::serial::ser_puts("mm: physical frame allocator initialized\n");
}

/// Allocate one zero-filled 4 KiB physical frame.
///
/// Returns its physical address, or None when no managed frame is available
/// or the bootloader did not provide a usable HHDM mapping.
pub fn alloc_frame() -> Option<u64> {
    // Reserve the frame while holding the lock, then clear it after releasing
    // the lock so a slow memory clear does not stall other allocator users.
    let physical_address = FRAME_ALLOCATOR.lock_irqsave().allocate()?;

    if zero_frame(physical_address) {
        Some(physical_address)
    } else {
        // Never expose an uncleared frame to a caller.
        FRAME_ALLOCATOR.lock_irqsave().release(physical_address);
        None
    }
}

/// Return a previously allocated physical frame to the allocator.
///
/// Invalid, unaligned, reserved, unmanaged, and already-free addresses are ignored.
pub fn free_frame(physical_address: u64) {
    FRAME_ALLOCATOR.lock_irqsave().release(physical_address);
}

/// Return (total_frames, free_frames) for the managed physical memory.
pub fn stats() -> (u64, u64) {
    let allocator = FRAME_ALLOCATOR.lock_irqsave();
    (allocator.total, allocator.free)
}
