//! Integers written in another radix: a negative one as its two's complement, at its own
//! width, with the formatter's prefix, padding and fill.

pub fn main() {
    println!("{:x} {:X} {:o} {:b}", 255_u8, 255_u8, 8_u8, 5_u8);
    println!("{:x} {:x} {:x}", -1_i8, -1_i32, -2_i64);
    println!("{:b}", -1_i16);
    println!("{:x}", -1_i128);
    println!("{:#x} {:#X} {:#o} {:#b}", 255, 255, 8, 5);
    println!(
        "[{:#010b}] [{:08X}] [{:>6x}] [{:*<6o}] [{:^#9x}]",
        5, 3054, 255, 8, 255
    );
    println!("[{:#06x}] [{:06x}]", -1_i8, -1_i8);
    println!("{:x} {:X}", u128::MAX, i64::MIN);
    println!("{:e} {:E}", 1234.5_f64, 0.00012_f32);
}
