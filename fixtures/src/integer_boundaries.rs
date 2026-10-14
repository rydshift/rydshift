//! Every width at the edges of its range: checked, wrapping, saturating and overflowing
//! arithmetic, bit queries, rotations, byte orders, Euclidean division, logarithms, parsing in
//! radixes and formatting in them. The values come from a slice, so nothing is known before
//! the program runs.

fn edges<T: Copy>(values: &[T]) -> (T, T) {
    (values[0], values[1])
}

macro_rules! report {
    ($name:literal, $int:ty) => {{
        let (low, high) = edges(&[<$int>::MIN, <$int>::MAX]);
        let one: $int = edges(&[1, 0]).0;
        println!("{} {} {}", $name, low, high);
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
        println!("  diff {} {}", high.abs_diff(low), low.abs_diff(high));
        println!(
            "  radix {:?} {:?} {:?} {:?}",
            <$int>::from_str_radix(&format!("{high:x}"), 16),
            <$int>::from_str_radix(&format!("{low:o}"), 8),
            <$int>::from_str_radix(&format!("{high:b}"), 2),
            <$int>::from_str_radix("zz", 36)
        );
        println!("  format {high:#x} {low:#o} {high:#b} {low:+} {high:>45} {low:<45}|");
    }};
}

macro_rules! signed {
    ($int:ty) => {{
        let (low, high) = edges(&[<$int>::MIN, <$int>::MAX]);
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
    }};
}

pub fn main() {
    report!("i8", i8);
    signed!(i8);
    report!("u8", u8);
    report!("i16", i16);
    signed!(i16);
    report!("u16", u16);
    report!("i32", i32);
    signed!(i32);
    report!("u32", u32);
    report!("i64", i64);
    signed!(i64);
    report!("u64", u64);
    report!("i128", i128);
    signed!(i128);
    report!("u128", u128);
}

pub fn panic_case_i8_min_divided_by_minus_one() {
    let (low, _) = edges(&[i8::MIN, 0]);
    let minus_one = edges(&[-1_i8, 0]).0;
    println!("{}", low / minus_one);
}

pub fn panic_case_i32_min_remainder_by_minus_one() {
    let (low, _) = edges(&[i32::MIN, 0]);
    let minus_one = edges(&[-1_i32, 0]).0;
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
