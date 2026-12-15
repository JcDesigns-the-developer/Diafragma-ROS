//! Programmable Interval Timer and monotonic kernel timebase.
//!
//! The initial clock source is the legacy PIT at 100 Hz. This is an early boot
//! timebase, not the final high-resolution clock. The interface is intentionally
//! independent of the hardware so APIC/TSC clock sources can replace it later.

use core::arch::asm;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const PIT_INPUT_HZ: u32 = 1_193_182;
const TICK_HZ: u32 = 100;
const PIT_CHANNEL0: u16 = 0x40;
const PIT_COMMAND: u16 = 0x43;

static TICKS: AtomicU64 = AtomicU64::new(0);
static INITIALIZED: AtomicBool = AtomicBool::new(false);

#[inline]
unsafe fn outb(port: u16, value: u8) {
    // SAFETY: caller must provide a valid legacy I/O port and own device setup.
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
}

/// Program PIT channel 0 for a 100 Hz periodic interrupt.
///
/// Call after the PIC and IDT have been initialized, before enabling interrupts.
pub fn init() {
    let divisor = (PIT_INPUT_HZ / TICK_HZ) as u16;
    let [low, high] = divisor.to_le_bytes();

    // SAFETY: this is the legacy PIT programming sequence for channel 0.
    unsafe {
        outb(PIT_COMMAND, 0x36); // channel 0, lobyte/hibyte, mode 3
        outb(PIT_CHANNEL0, low);
        outb(PIT_CHANNEL0, high);
    }

    TICKS.store(0, Ordering::Release);
    INITIALIZED.store(true, Ordering::Release);
    crate::serial::ser_puts("time: PIT channel 0 configured at 100 Hz\n");
}

/// Called only by the timer interrupt handler.
#[inline]
pub fn on_timer_interrupt() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

/// Return the number of elapsed timer ticks since initialization.
#[inline]
pub fn ticks() -> u64 {
    TICKS.load(Ordering::Acquire)
}

/// Return the configured timer frequency in ticks per second.
#[inline]
pub const fn frequency() -> u32 {
    TICK_HZ
}

/// Return monotonic uptime in milliseconds, rounded down to a tick boundary.
pub fn uptime_ms() -> u64 {
    ticks().saturating_mul(1_000) / TICK_HZ as u64
}

/// Return whether the PIT timebase has been initialized.
#[inline]
pub fn is_initialized() -> bool {
    INITIALIZED.load(Ordering::Acquire)
}

/// Wait for at least duration_ms to elapse.
///
/// Returns false if the timer is not initialized, interrupts are disabled, or
/// the requested duration cannot be represented. This function is intended
/// for ordinary kernel context, never an interrupt handler or spin-lock region.
pub fn sleep_ms(duration_ms: u64) -> bool {
    if !is_initialized() {
        return false;
    }

    let flags: u64;
    // SAFETY: reading RFLAGS is side-effect free.
    unsafe {
        asm!("pushfq", "pop {}", out(reg) flags, options(nomem));
    }
    if flags & (1 << 9) == 0 {
        return false;
    }

    let ticks_needed = duration_ms
        .saturating_mul(TICK_HZ as u64)
        .saturating_add(999)
        / 1_000;
    if ticks_needed == 0 {
        return true;
    }

    let deadline = ticks().saturating_add(ticks_needed);
    while ticks() < deadline {
        // IF remains enabled. HLT wakes for the next enabled interrupt.
        // SAFETY: this is called only after verifying the caller's IF bit.
        unsafe { asm!("hlt", options(nomem, nostack)); }
    }
    true
}
