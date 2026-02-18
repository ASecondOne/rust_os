use core::arch::asm;

use crate::timer;

core::arch::global_asm!(include_str!("interrupts.s"));

const PIC1_CMD: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_CMD: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const PIT_CMD: u16 = 0x43;
const PIT_CH0: u16 = 0x40;
const PIT_BASE_HZ: u32 = 1_193_182;

const IDT_FLAGS_INTERRUPT_GATE: u8 = 0x8E;
const IRQ0_VECTOR: usize = 32;

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    zero: u8,
    flags: u8,
    offset_high: u16,
}

impl IdtEntry {
    const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            zero: 0,
            flags: 0,
            offset_high: 0,
        }
    }

    fn new(handler_addr: u32, selector: u16, flags: u8) -> Self {
        Self {
            offset_low: handler_addr as u16,
            selector,
            zero: 0,
            flags,
            offset_high: (handler_addr >> 16) as u16,
        }
    }
}

#[repr(C, packed)]
struct IdtPtr {
    limit: u16,
    base: u32,
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];

extern "C" {
    fn irq0_stub();
}

pub fn init(pit_hz: u32) {
    unsafe {
        let code_selector = current_cs();
        IDT[IRQ0_VECTOR] = IdtEntry::new(
            irq0_stub as usize as u32,
            code_selector,
            IDT_FLAGS_INTERRUPT_GATE,
        );
        let idt_ptr = IdtPtr {
            limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: IDT.as_ptr() as u32,
        };
        asm!("lidt [{0}]", in(reg) &idt_ptr, options(readonly, nostack, preserves_flags));
    }

    remap_pic();
    set_pic_masks();
    init_pit(pit_hz.max(1));

    unsafe {
        asm!("sti", options(nomem, nostack, preserves_flags));
    }
}

#[no_mangle]
pub extern "C" fn timer_interrupt_handler() {
    timer::tick();
    unsafe {
        outb(PIC1_CMD, 0x20);
    }
}

fn remap_pic() {
    unsafe {
        let pic1_mask = inb(PIC1_DATA);
        let pic2_mask = inb(PIC2_DATA);

        outb(PIC1_CMD, 0x11);
        io_wait();
        outb(PIC2_CMD, 0x11);
        io_wait();

        outb(PIC1_DATA, 0x20);
        io_wait();
        outb(PIC2_DATA, 0x28);
        io_wait();

        outb(PIC1_DATA, 0x04);
        io_wait();
        outb(PIC2_DATA, 0x02);
        io_wait();

        outb(PIC1_DATA, 0x01);
        io_wait();
        outb(PIC2_DATA, 0x01);
        io_wait();

        outb(PIC1_DATA, pic1_mask);
        outb(PIC2_DATA, pic2_mask);
    }
}

fn set_pic_masks() {
    unsafe {
        // Unmask timer (IRQ0) and cascade (IRQ2), mask the rest.
        outb(PIC1_DATA, 0xFA);
        outb(PIC2_DATA, 0xFF);
    }
}

fn init_pit(hz: u32) {
    let divisor = (PIT_BASE_HZ / hz).clamp(1, u16::MAX as u32) as u16;
    unsafe {
        outb(PIT_CMD, 0x36);
        outb(PIT_CH0, (divisor & 0xFF) as u8);
        outb(PIT_CH0, (divisor >> 8) as u8);
    }
}

#[inline]
unsafe fn outb(port: u16, value: u8) {
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") value, options(nostack, nomem, preserves_flags));
    }
}

#[inline]
unsafe fn inb(port: u16) -> u8 {
    let mut value: u8;
    unsafe {
        asm!("in al, dx", in("dx") port, out("al") value, options(nostack, nomem, preserves_flags));
    }
    value
}

#[inline]
fn io_wait() {
    unsafe {
        outb(0x80, 0);
    }
}

#[inline]
unsafe fn current_cs() -> u16 {
    let cs: u16;
    unsafe {
        asm!("mov {0:x}, cs", out(reg) cs, options(nostack, nomem, preserves_flags));
    }
    cs
}
