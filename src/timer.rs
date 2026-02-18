use core::arch::asm;
use core::sync::atomic::{AtomicU32, Ordering};

static TICKS: AtomicU32 = AtomicU32::new(0);

pub fn tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

pub fn current_ticks() -> u32 {
    TICKS.load(Ordering::Relaxed)
}

pub fn sleep_ticks(ticks: u64) {
    let wait = ticks.min(u32::MAX as u64) as u32;
    let start = current_ticks();
    while current_ticks().wrapping_sub(start) < wait {
        unsafe {
            // Sleep until the next hardware interrupt (PIT IRQ0).
            asm!("hlt", options(nomem, nostack));
        }
    }
}
