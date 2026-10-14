//! The operators wrap.

fn add<T: std::ops::Add<Output = T>>(left: T, right: T) -> T {
    left + right
}

fn sub<T: std::ops::Sub<Output = T>>(left: T, right: T) -> T {
    left - right
}

fn mul<T: std::ops::Mul<Output = T>>(left: T, right: T) -> T {
    left * right
}

fn neg<T: std::ops::Neg<Output = T>>(value: T) -> T {
    -value
}

fn shl(value: i32, amount: u32) -> i32 {
    value << amount
}

pub fn main() {
    println!(
        "{} {} {}",
        add(i8::MAX, 1),
        add(u8::MAX, 1),
        add(i32::MAX, 1)
    );
    println!("{} {}", add(i64::MAX, 1), add(u128::MAX, 1));
    println!("{} {} {}", sub(0_u16, 1), sub(i16::MIN, 1), sub(0_usize, 1));
    println!("{} {}", mul(i32::MAX, 2), mul(u64::MAX, 3));
    println!("{} {}", neg(i32::MIN), neg(i128::MIN));
    let mut counter = u8::MAX;
    counter += 2;
    println!("{counter}");
    println!("{}", shl(1, 33));
}

pub fn panic_case_division_by_zero_still_panics() {
    let divisor = sub(1_i32, 1);
    println!("{}", 7 / divisor);
}

pub fn panic_case_minimum_over_negative_one_still_panics() {
    println!("{}", i32::MIN / neg(1));
}
