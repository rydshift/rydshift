//! Every width overflows where Rust's does, with Rust's message. The operands come from a
//! vector so that nothing is known before the program runs.

fn operands<T: Copy>(values: &[T]) -> (T, T) {
    (values[0], values[1])
}

pub fn main() {
    let (left, right) = operands(&[i8::MAX, 0]);
    println!("{}", left + right);
}

pub fn panic_case_i8_add() {
    let (left, right) = operands(&[i8::MAX, 1]);
    println!("{}", left + right);
}

pub fn panic_case_u16_sub() {
    let (left, right) = operands(&[0_u16, 1]);
    println!("{}", left - right);
}

pub fn panic_case_i32_mul() {
    let (left, right) = operands(&[i32::MAX, 2]);
    println!("{}", left * right);
}

pub fn panic_case_i64_neg() {
    let (value, _) = operands(&[i64::MIN, 0]);
    println!("{}", -value);
}

pub fn panic_case_u32_shl() {
    let (value, amount) = operands(&[1_u32, 32]);
    println!("{}", value << amount);
}

pub fn panic_case_i128_pow() {
    let (value, _) = operands(&[3_i128, 0]);
    println!("{}", value.pow(81));
}

pub fn panic_case_i16_abs() {
    let (value, _) = operands(&[i16::MIN, 0]);
    println!("{}", value.abs());
}

pub fn panic_case_u64_rem_by_zero() {
    let (left, right) = operands(&[7_u64, 0]);
    println!("{}", left % right);
}

pub fn panic_case_usize_sub() {
    let (left, right) = operands(&[0_usize, 1]);
    println!("{}", left - right);
}

pub fn panic_case_u8_sum() {
    let values = [200_u8, 100];
    println!("{}", values.iter().sum::<u8>());
}
