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
    integer_exponents();
    println!("{}", hexes(&[255_u16, 4096]));
}

/// An integer's exponent form: trailing zeros dropped, or a precision met by zeros or by
/// rounding half to even, with a carry that moves the point.
fn integer_exponents() {
    println!(
        "{:e} {:E} {:e} {:e}",
        0_u8,
        1_000_i32,
        -1_234_500_i64,
        u128::MAX
    );
    println!(
        "{:.2e} {:.6e} {:.0e} {:.1e}",
        1_234_i32, 42_u8, 25_u16, 995_u32
    );
    println!(
        "{:.1e} {:.1e} {:+e} [{:>10e}] [{:010.2e}]",
        125_i32, 135_i32, 7_u8, 15_i8, -1_500_i16
    );
    println!("{}", exponents(&[10_u64, 1_000_000, 123]));
}

fn exponents<T: std::fmt::LowerExp>(values: &[T]) -> String {
    values
        .iter()
        .map(|value| format!("{value:e}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn hexes<T: std::fmt::UpperHex>(values: &[T]) -> String {
    values
        .iter()
        .map(|value| format!("{value:#X}"))
        .collect::<Vec<_>>()
        .join(" ")
}
