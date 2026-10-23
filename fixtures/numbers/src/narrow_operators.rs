// The operators of the widths to 32 bits, written as JavaScript's own: every result is in range.

fn signed_division(dividend: i32, divisor: i32) -> (i32, i32) {
    (dividend / divisor, dividend % divisor)
}

fn unsigned_bits(left: u32, right: u32) -> (u32, u32, u32, u32) {
    (left & right, left | right, left ^ right, !left)
}

fn shifts(value: u32, amount: u32) -> (u32, u32) {
    (value << amount, value >> amount)
}

fn signed_shifts(value: i32, amount: u32) -> (i32, i32) {
    (value << amount, value >> amount)
}

fn small(left: u8, right: u8) -> (u8, u8, u8, u8, u8) {
    (
        left + right,
        left - right,
        left * 2,
        left / right,
        left % right,
    )
}

fn negated(value: i16) -> i16 {
    -value
}

fn compound(mut total: i32, values: &[i32]) -> i32 {
    for value in values {
        total += value;
        total *= 2;
        total -= 1;
        total /= 3;
    }
    total
}

pub fn main() {
    println!("{:?}", signed_division(7, 2));
    println!("{:?}", signed_division(-7, 2));
    println!("{:?}", signed_division(7, -2));
    println!("{:?}", signed_division(-7, -2));
    println!("{:?}", signed_division(1, 5));
    println!("{:?}", unsigned_bits(0x8000_0001, 0xF000_000F));
    println!("{:?}", unsigned_bits(0xFFFF_FFFF, 0x0000_FFFF));
    println!("{:?}", shifts(1, 31));
    println!("{:?}", shifts(0xC000_0000, 1));
    println!("{:?}", shifts(0x8000_0000, 31));
    println!("{:?}", signed_shifts(-8, 1));
    println!("{:?}", signed_shifts(1, 30));
    println!("{:?}", small(100, 7));
    println!("{}", negated(12345));
    println!("{}", negated(-32767));
    println!("{}", compound(10, &[1, -2, 300, -4000]));
    let max = i32::MAX;
    let min = i32::MIN;
    println!("{} {} {} {}", max, min, max - 1, min + 1);
    println!("{} {}", u32::MAX, u32::MAX - 1);
    println!(
        "{} {}",
        0u8.wrapping_sub(1),
        250u8.checked_add(10).is_none()
    );
}
