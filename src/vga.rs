const VGA_W: usize = 80;
const VGA_H: usize = 25;
const VGA: *mut u8 = 0xb8000 as *mut u8;
static mut CURSOR_ROW: usize = 0;
static mut CURSOR_COL: usize = 0;

fn put_byte(b: u8, color: u8) {
    unsafe {
        if b == b'\n' {
            CURSOR_COL = 0;
            CURSOR_ROW += 1;
        } else {
            let i = (CURSOR_ROW * VGA_W + CURSOR_COL) * 2;
            *VGA.add(i) = b;
            *VGA.add(i + 1) = color;
            CURSOR_COL += 1;
            if CURSOR_COL >= VGA_W {
                CURSOR_COL = 0;
                CURSOR_ROW += 1;
            }
        }

        if CURSOR_ROW >= VGA_H {
            CURSOR_ROW = VGA_H - 1;
        }
    }
}

pub fn clear_screen(color: u8) {
    for i in 0..(VGA_W * VGA_H) {
        unsafe {
            *VGA.add(i * 2) = b' ';
            *VGA.add(i * 2 + 1) = color;
        }
    }
    unsafe {
        CURSOR_ROW = 0;
        CURSOR_COL = 0;
    }
}

pub fn write_text(s: &str, color: u8) {
    for b in s.bytes() {
        put_byte(b, color);
    }
}
