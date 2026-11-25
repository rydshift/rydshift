//! Covers: fixtures::numerics, fixtures::issue_numerics, fixtures::integer_boundaries,
//! fixtures::integer_overflow_panics, fixtures::integer_wide_casts, fixtures::usize_limits,
//! fixtures::pointer_integers.
//! Every integer width at the edges of its range, the values read from a slice so nothing is
//! known before the program runs: checked, wrapping, saturating and overflowing arithmetic, bit
//! queries, rotations, byte orders, Euclidean and signed division, logarithms, powers, radix
//! parsing and formatting; every cast between widths, from floats saturating, to floats rounding
//! once; `usize` past 2^53; function pointers' addresses and identity; and each overflow's panic.

use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

fn edges<T: Copy>(values: &[T]) -> (T, T) {
    (values[0], values[1])
}

macro_rules! report {
    ($int:ty) => {{
        let (low, high) = edges(&[<$int>::MIN, <$int>::MAX]);
        let one: $int = edges(&[1, 0]).0;
        println!("{} {low} {high}", stringify!($int));
        println!(
            "  checked {:?} {:?} {:?} {:?}",
            high.checked_add(one),
            low.checked_sub(one),
            high.checked_mul(high),
            low.checked_div(one)
        );
        println!(
            "  wrapping {} {} {} {}",
            high.wrapping_add(one),
            low.wrapping_sub(one),
            high.wrapping_mul(high),
            low.wrapping_neg()
        );
        println!(
            "  saturating {} {} {}",
            high.saturating_add(one),
            low.saturating_sub(one),
            high.saturating_mul(high)
        );
        println!(
            "  overflowing {:?} {:?} {:?}",
            high.overflowing_add(one),
            low.overflowing_sub(one),
            high.overflowing_mul(high)
        );
        println!(
            "  bits {} {} {} {} {}",
            high.count_ones(),
            low.leading_zeros(),
            high.trailing_zeros(),
            low.trailing_ones(),
            high.leading_ones()
        );
        println!(
            "  rotate {} {} {} {}",
            high.rotate_left(3),
            low.rotate_right(1),
            high.swap_bytes(),
            low.reverse_bits()
        );
        println!("  bytes {:?} {:?}", high.to_be_bytes(), low.to_le_bytes());
        println!(
            "  euclid {} {} {:?} {:?}",
            high.rem_euclid(7),
            low.div_euclid(3),
            low.checked_rem_euclid(0),
            high.checked_div_euclid(one)
        );
        println!(
            "  log {} {} {:?}",
            high.ilog2(),
            high.ilog10(),
            low.checked_ilog2()
        );
        println!(
            "  pow {:?} {} {:?}",
            <$int>::checked_pow(2, <$int>::BITS - 1),
            <$int>::wrapping_pow(2, <$int>::BITS),
            <$int>::overflowing_pow(3, <$int>::BITS)
        );
        println!(
            "  diff {} {} shift {}",
            high.abs_diff(low),
            low.abs_diff(high),
            high >> 1
        );
        println!(
            "  radix {:?} {:?} {:?} {:?}",
            <$int>::from_str_radix(&format!("{high:x}"), 16),
            <$int>::from_str_radix(&format!("{low:o}"), 8),
            <$int>::from_str_radix(&format!("{high:b}"), 2),
            <$int>::from_str_radix("zz", 36)
        );
        println!("  format {high:#x} {low:#o} {high:#b} {low:+} {high:>45} {low:<45}|");
        println!(
            "  parse {:?} {:?}",
            "99".parse::<$int>(),
            "-8".parse::<$int>()
        );
    }};
}

macro_rules! signed {
    ($int:ty) => {{
        let (low, high) = edges(&[<$int>::MIN, <$int>::MAX]);
        let (seven, two) = edges(&[7 as $int, 2]);
        println!(
            "  signed {} {:?} {:?} {} {} {}",
            low.unsigned_abs(),
            low.checked_neg(),
            low.checked_abs(),
            high.signum(),
            low.signum(),
            low.wrapping_abs()
        );
        println!(
            "  overflowing {:?} {:?} {:?}",
            low.overflowing_neg(),
            low.overflowing_abs(),
            low.overflowing_div(-1)
        );
        println!(
            "  checked {:?} {:?} {}",
            low.checked_div(-1),
            low.checked_rem(-1),
            low.wrapping_rem(-1)
        );
        println!(
            "  division {:?}",
            (
                -seven / two,
                -seven % two,
                seven / -two,
                seven % -two,
                (-seven).rem_euclid(two),
                (-seven).div_euclid(two)
            )
        );
    }};
}

/// Every cast of `$value` to each integer width.
macro_rules! casts {
    ($value:expr) => {{
        let value = black_box($value);
        println!(
            "{} as {:?} {:?}",
            value,
            (
                value as u8,
                value as u16,
                value as u32,
                value as u64,
                value as u128,
                value as usize
            ),
            (
                value as i8,
                value as i16,
                value as i32,
                value as i64,
                value as i128,
                value as isize
            )
        );
    }};
}

fn widths() {
    report!(i8);
    signed!(i8);
    report!(u8);
    report!(i16);
    signed!(i16);
    report!(u16);
    report!(i32);
    signed!(i32);
    report!(u32);
    report!(i64);
    signed!(i64);
    report!(u64);
    report!(i128);
    signed!(i128);
    report!(u128);
    report!(isize);
    signed!(isize);
    report!(usize);
}

fn conversions() {
    casts!(-1i8);
    casts!(255u8);
    casts!(300i16);
    casts!(65_535u16);
    casts!(70_000i32);
    casts!(u32::MAX);
    casts!(4_294_967_297i64);
    casts!(u64::MAX);
    casts!(i128::MAX);
    casts!(-1i128);
    casts!(u128::MAX);
    casts!(-1isize);
    casts!(usize::MAX);
    println!(
        "{} {} {} {} {}",
        3.7f64 as i32,
        -3.7f64 as u8,
        black_box(f64::NAN) as i32,
        1e20f64 as i32,
        f32::INFINITY as i128
    );
    println!(
        "{} {} {} {}",
        1e20_f32 as u64, -1.5_f64 as u64, 1e40_f64 as u128, 'a' as u32
    );
    println!(
        "{:?} {} {} {}",
        97u8 as char,
        i64::MAX as f64,
        true as i32,
        255.0_f64 as u8
    );
    let past_tie: u64 = (1 << 60) + (1 << 36) + 1;
    let wide: u128 = (1 << 100) + (1 << 76) + 1;
    println!(
        "{} {} {} {}",
        past_tie as f32,
        -(past_tie as i64) as f32,
        wide as f32,
        -(wide as i128) as f32
    );
    println!(
        "{} {} {} {}",
        u64::MAX as f32,
        i64::MIN as f32,
        u128::MAX as f32,
        16_777_217_u32 as f32
    );
    let past_double_tie: u128 = (1 << 100) + (1 << 47) + 1;
    println!(
        "{} {} {} {}",
        past_double_tie as f64,
        u64::MAX as f64,
        9_007_199_254_740_993_u64 as f64,
        i128::MIN as f64
    );
}

fn pointed_value() -> i32 {
    3
}

/// Whether generic code reads one address of a function pointer of its own parameter's type
/// however often it reads it.
#[expect(
    unpredictable_function_pointer_comparisons,
    reason = "function-pointer identity"
)]
fn generic_address<T>(function: fn(T) -> T) -> (bool, bool, bool) {
    let same = function;
    (
        function as usize == same as usize,
        function == same,
        std::ptr::fn_addr_eq(function, same),
    )
}

fn kept<T>(value: T) -> T {
    value
}

#[expect(
    unpredictable_function_pointer_comparisons,
    reason = "function-pointer identity"
)]
fn values() {
    let function: fn() -> i32 = pointed_value;
    let same = function;
    let (first_address, second_address) = (function as usize, function as usize);
    println!(
        "{:?} {:?}",
        (first_address != 0, first_address == second_address),
        (
            function == same,
            function != same,
            std::ptr::fn_addr_eq(function, same)
        )
    );
    println!("{:?}", generic_address::<i32>(kept));
    println!(
        "{} {} {} {}",
        0b1100u8 & 0b1010u8,
        0b1100u8 | 0b0011u8,
        0b1100u8 ^ 0b1010u8,
        !0b1111_0000u8
    );
    println!(
        "{} {} {} {} {}",
        3i32.pow(4),
        (-9i32).abs(),
        (-9i32).signum(),
        -1i32 >> 1,
        1u32 << 31
    );
    println!(
        "{:?}",
        (
            black_box(3i32).min(7),
            black_box(3i32).max(7),
            black_box(12i32).clamp(0, 10)
        )
    );
    println!("{:?} {:?}", 0.1f32 + 0.2f32, (0.1f32 + 0.2f32) * 10.0f32);
    println!(
        "{:?}",
        (
            2.9f64.floor(),
            9.0f64.sqrt(),
            2.0f64.powi(10),
            9.0f64.powf(0.5),
            3.0f64.hypot(4.0),
            std::f64::consts::PI.to_degrees()
        )
    );
    println!(
        "{:?}",
        (
            [1i64, 2, 3].into_iter().sum::<i64>(),
            [1u64, 2, 3].into_iter().sum::<u64>(),
            [1i128, 2, 3].into_iter().sum::<i128>()
        )
    );
    println!(
        "{:?} {:?} {:?}",
        (
            std::cmp::max(1i64, 2),
            std::cmp::max(1u64, 2),
            std::cmp::max(1i128, 2)
        ),
        "1.25".parse::<f32>(),
        "-2.5".parse::<f64>()
    );
    let below: usize = 9_007_199_254_740_990;
    println!(
        "{below} {:?} {:?}",
        below.checked_add(1),
        below.checked_sub(below + 1)
    );
    println!(
        "{} {} {}",
        usize::MAX.wrapping_add(2),
        0_usize.wrapping_sub(1) == usize::MAX,
        usize::MAX.saturating_add(5) == usize::MAX
    );
    let shifted: usize = 1 << 52;
    println!(
        "{shifted} {} {}",
        shifted.count_ones(),
        vec![0_u8; 3].len() * (1 << 50)
    );
}

fn hash(text: &str) -> usize {
    let mut value = 0usize;
    for byte in text.bytes() {
        value = value.rotate_left(5) ^ usize::from(byte);
        value = value.wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    value
}

fn indexed(values: &[u8], index: usize) -> u8 {
    *std::ops::Index::index(values, index)
}

/// Pointer-sized integers stay numbers while safe and become exact past that range.
fn pointer_sized() {
    for text in ["", "a", "rydshift", "FxHash-style"] {
        println!("{text:?}: {}", hash(text));
    }
    let safe = 1usize << 53;
    let Ok(parsed) = "9007199254740995".parse::<usize>() else {
        return;
    };
    println!("{} {parsed} {:?}", safe + 17, u64::try_from(parsed));
    for value in (safe - 1)..(safe + 2) {
        print!("{value} ");
    }
    println!();
    let mut text = "exact".to_owned();
    text.truncate(safe + 1);
    let atomic = AtomicUsize::new(safe + 1);
    println!(
        "{text} {} {}",
        atomic.fetch_add(2, Ordering::Relaxed),
        atomic.load(Ordering::Relaxed)
    );
}

pub fn main() {
    widths();
    conversions();
    values();
    pointer_sized();
}

pub fn panic_case_index_past_number() {
    println!("{}", indexed(&[7], (1usize << 53) + 1));
}

pub fn panic_case_i8_add() {
    let (left, right) = edges(&[i8::MAX, 1]);
    println!("{}", left + right);
}

pub fn panic_case_u8_add() {
    let (left, right) = edges(&[u8::MAX, 1]);
    println!("{}", left + right);
}

pub fn panic_case_i32_add() {
    println!("{}", black_box(i32::MAX) + 1);
}

pub fn panic_case_u16_sub() {
    let (left, right) = edges(&[0_u16, 1]);
    println!("{}", left - right);
}

pub fn panic_case_u8_sub() {
    println!("{}", black_box(0u8) - 1);
}

pub fn panic_case_i32_sub() {
    println!("{}", black_box(i32::MIN) - 1);
}

pub fn panic_case_usize_sub() {
    let (left, right) = edges(&[0_usize, 1]);
    println!("{}", left - right);
}

pub fn panic_case_i32_mul() {
    let (left, right) = edges(&[i32::MAX, 2]);
    println!("{}", left * right);
}

pub fn panic_case_u8_mul() {
    println!("{}", black_box(200u8) * 2);
}

pub fn panic_case_i64_neg() {
    let (value, _) = edges(&[i64::MIN, 0]);
    println!("{}", -value);
}

pub fn panic_case_u32_shl() {
    let (value, amount) = edges(&[1_u32, 32]);
    println!("{}", value << amount);
}

pub fn panic_case_i128_pow() {
    let (value, _) = edges(&[3_i128, 0]);
    println!("{}", value.pow(81));
}

pub fn panic_case_i16_abs() {
    let (value, _) = edges(&[i16::MIN, 0]);
    println!("{}", value.abs());
}

pub fn panic_case_u64_rem_by_zero() {
    let (left, right) = edges(&[7_u64, 0]);
    println!("{}", left % right);
}

pub fn panic_case_i32_division_by_zero() {
    println!("{}", 1i32 / black_box(0));
}

pub fn panic_case_u8_division_by_zero() {
    println!("{}", 1u8 / black_box(0));
}

pub fn panic_case_i8_min_div_minus_one() {
    let (low, minus_one) = edges(&[i8::MIN, -1]);
    println!("{}", low / minus_one);
}

pub fn panic_case_i32_min_div_minus_one() {
    println!("{}", black_box(i32::MIN) / -1);
}

pub fn panic_case_i32_min_rem_minus_one() {
    let (low, minus_one) = edges(&[i32::MIN, -1]);
    println!("{}", low % minus_one);
}

pub fn panic_case_u64_ilog_of_zero() {
    let (zero, _) = edges(&[0_u64, 0]);
    println!("{}", zero.ilog2());
}

pub fn panic_case_u128_rem_euclid_by_zero() {
    let (value, zero) = edges(&[u128::MAX, 0]);
    println!("{}", value.rem_euclid(zero));
}

pub fn panic_case_u8_sum() {
    println!("{}", [200_u8, 100].iter().sum::<u8>());
}
