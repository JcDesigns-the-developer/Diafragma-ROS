//! Allocation-free synchronization primitives for the kernel.
//!
//! SpinLock provides CPU-to-CPU mutual exclusion. lock_irqsave additionally
//! masks local interrupts before acquisition and restores the previous IF state
//! after release. Neither lock is recursive or suitable for long operations.

use core::cell::UnsafeCell;
use core::hint::spin_loop;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::{AtomicBool, Ordering};

const RFLAGS_IF: u64 = 1 << 9;

#[inline]
fn irq_save() -> u64 {
    let flags: u64;
    // SAFETY: pushfq/pop preserve the stack; CLI only changes local interrupt
    // enable state. The caller restores the saved IF bit after unlocking.
    unsafe {
        core::arch::asm!(
            "pushfq",
            "pop {}",
            "cli",
            out(reg) flags,
            options(nomem)
        );
    }
    flags
}

#[inline]
fn irq_restore(flags: u64) {
    if flags & RFLAGS_IF != 0 {
        // SAFETY: only re-enable interrupts when this context entered with IF set.
        unsafe { core::arch::asm!("sti", options(nomem, nostack, preserves_flags)); }
    }
}

/// A non-recursive spin lock for short kernel critical sections.
pub struct SpinLock<T: ?Sized> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: access to value is serialized by locked.
unsafe impl<T: ?Sized + Send> Sync for SpinLock<T> {}
unsafe impl<T: ?Sized + Send> Send for SpinLock<T> {}

impl<T> SpinLock<T> {
    /// Create an unlocked spin lock around value.
    pub const fn new(value: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    /// Acquire the lock, spinning until it becomes available.
    #[must_use]
    pub fn lock(&self) -> SpinLockGuard<'_, T> {
        self.acquire();
        SpinLockGuard { lock: self }
    }

    /// Acquire the lock with local interrupts disabled.
    ///
    /// This prevents an interrupt handler on this CPU from preempting a lock
    /// owner and deadlocking while trying to acquire the same lock. It does not
    /// stop other CPUs from running.
    #[must_use]
    pub fn lock_irqsave(&self) -> SpinLockIrqGuard<'_, T> {
        let flags = irq_save();
        self.acquire();
        SpinLockIrqGuard { lock: self, flags }
    }

    /// Attempt to acquire the lock without waiting.
    pub fn try_lock(&self) -> Option<SpinLockGuard<'_, T>> {
        self.locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()
            .map(|_| SpinLockGuard { lock: self })
    }

    /// Attempt to acquire the lock with local interrupts disabled.
    pub fn try_lock_irqsave(&self) -> Option<SpinLockIrqGuard<'_, T>> {
        let flags = irq_save();
        match self.locked.compare_exchange(
            false,
            true,
            Ordering::Acquire,
            Ordering::Relaxed,
        ) {
            Ok(_) => Some(SpinLockIrqGuard { lock: self, flags }),
            Err(_) => {
                irq_restore(flags);
                None
            }
        }
    }

    /// Return whether the lock appears to be held. Observation only.
    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::Relaxed)
    }

    /// Mutably access the value when the lock itself is exclusively borrowed.
    pub fn get_mut(&mut self) -> &mut T {
        self.value.get_mut()
    }

    #[inline]
    fn acquire(&self) {
        loop {
            while self.locked.load(Ordering::Relaxed) {
                spin_loop();
            }

            if self
                .locked
                .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_ok()
            {
                return;
            }
        }
    }
}

/// RAII guard for a regular spin lock.
pub struct SpinLockGuard<'a, T: ?Sized> {
    lock: &'a SpinLock<T>,
}

impl<T: ?Sized> Deref for SpinLockGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // SAFETY: this guard represents unique lock ownership.
        unsafe { &*self.lock.value.get() }
    }
}

impl<T: ?Sized> DerefMut for SpinLockGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: this guard represents unique lock ownership.
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T: ?Sized> Drop for SpinLockGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
    }
}

/// RAII guard that restores the caller's previous interrupt-enable state.
pub struct SpinLockIrqGuard<'a, T: ?Sized> {
    lock: &'a SpinLock<T>,
    flags: u64,
}

impl<T: ?Sized> Deref for SpinLockIrqGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // SAFETY: this guard represents unique lock ownership.
        unsafe { &*self.lock.value.get() }
    }
}

impl<T: ?Sized> DerefMut for SpinLockIrqGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: this guard represents unique lock ownership.
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T: ?Sized> Drop for SpinLockIrqGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
        irq_restore(self.flags);
    }
}
