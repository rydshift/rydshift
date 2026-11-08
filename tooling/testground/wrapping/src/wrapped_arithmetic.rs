//! Covers: fixtures_wrapping::wrapping_operators, fixtures_wrapping::wrapping_std_methods.
//! Without overflow checks the operators wrap, generic or not, compound assignments and shifts
//! too, and so do the powers, absolute values, sums and products the standard library computes;
//! `checked_` and `overflowing_` methods say so whatever the setting, and division by zero still
//! panics.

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

fn values() -> Vec<i32> {
    vec![i32::MAX, i32::MAX, 3]
}

fn shl(value: i32, amount: u32) -> i32 {
    value << amount
}

pub fn main() {
    println!(
        "{} {} {} {} {}",
        add(i8::MAX, 1),
        add(u8::MAX, 1),
        add(i32::MAX, 1),
        add(i64::MAX, 1),
        add(u128::MAX, 1)
    );
    println!(
        "{} {} {} {} {} {} {}",
        sub(0_u16, 1),
        sub(i16::MIN, 1),
        sub(0_usize, 1),
        mul(i32::MAX, 2),
        mul(u64::MAX, 3),
        neg(i32::MIN),
        neg(i128::MIN)
    );
    let mut counter = u8::MAX;
    counter += 2;
    println!("{counter} {}", shl(1, 33));
    let values = values();
    println!(
        "{} {} {} {} {}",
        3_i32.pow(21),
        2_u8.pow(9),
        i32::MIN.abs(),
        i64::MIN.abs(),
        values.iter().sum::<i32>()
    );
    println!(
        "{} {} {}",
        values.iter().product::<i32>(),
        (1_u8..=200).map(u32::from).sum::<u32>(),
        (250_u8..=255).sum::<u8>()
    );
    println!(
        "{:?} {:?} {:?} {} {}",
        3_i32.checked_pow(21),
        i32::MIN.checked_abs(),
        i32::MAX.overflowing_add(1),
        (-7_i32).rem_euclid(3),
        i32::MIN.wrapping_div(-1)
    );
}

pub fn panic_case_division_by_zero_still_panics() {
    println!("{}", 7 / sub(1_i32, 1));
}

pub fn panic_case_minimum_over_negative_one_still_panics() {
    println!("{}", i32::MIN / neg(1));
}
