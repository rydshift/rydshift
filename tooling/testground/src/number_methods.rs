//! Covers: fixtures::wrapping_saturating, fixtures::std_numerics.
//! `num::Wrapping` and `num::Saturating`: every operator by value and by reference, compound
//! assignments, the field, patterns, formats, comparisons, hashing, sums, generic code and each
//! made by its constructor named as a function; and the integer, float, byte and ordering
//! methods of the standard library one by one.

use std::collections::HashSet;
use std::fmt::Display;
use std::num::{NonZero, Saturating, Wrapping};
use std::ops::{Add, Neg};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Counters {
    turns: Wrapping<u8>,
    level: Saturating<i8>,
}

fn doubled<T: Add<Output = T> + Copy>(value: T) -> T {
    value + value
}

fn negated<T: Neg<Output = T>>(value: T) -> T {
    -value
}

fn shown<T: Display>(value: T) -> String {
    format!("[{value}]")
}

#[expect(
    clippy::op_ref,
    reason = "the fixture holds the operators the standard library implements for references"
)]
fn wrapping() {
    let big = Wrapping(250_u8);
    let small = Wrapping(10_u8);
    println!(
        "add {} sub {} mul {}",
        big + small,
        small - big,
        big * small
    );
    println!("div {} rem {}", big / small, big % Wrapping(7));
    println!("min div {}", Wrapping(i8::MIN) / Wrapping(-1));
    println!("min rem {}", Wrapping(i8::MIN) % Wrapping(-1));
    println!(
        "and {} or {} xor {} not {}",
        big & small,
        big | small,
        big ^ small,
        !small
    );
    println!("neg {} neg signed {}", -small, -Wrapping(i32::MIN));
    println!("shl {} shr {}", Wrapping(1_u8) << 9, Wrapping(128_u8) >> 10);
    println!(
        "by reference {} {} {}",
        &big + small,
        big + &small,
        &big + &small
    );
    println!("neg by reference {} not by reference {}", -&small, !&small);

    let mut counted = Wrapping(200_u8);
    counted += Wrapping(100);
    counted += 7;
    counted -= &Wrapping(1);
    counted *= 3;
    counted /= Wrapping(2);
    counted %= 50;
    counted &= Wrapping(0xFF);
    counted |= 1;
    counted ^= Wrapping(2);
    counted <<= 3;
    counted >>= 1;
    println!("assigned {counted}");

    counted.0 = 255;
    counted.0 += 0;
    let field = &mut counted.0;
    *field -= 5;
    println!("field {}", counted.0);
    let Wrapping(inner) = counted;
    println!("pattern {inner}");
    match Wrapping(3_u16) {
        Wrapping(0) => println!("zero"),
        Wrapping(other) => println!("matched {other}"),
    }
}

#[expect(
    clippy::op_ref,
    reason = "the fixture holds the operators the standard library implements for references"
)]
fn saturating() {
    let big = Saturating(120_i8);
    let small = Saturating(-100_i8);
    println!("add {} sub {} mul {}", big + big, small - big, big * small);
    println!(
        "div {} rem {}",
        Saturating(i8::MIN) / Saturating(-1),
        big % Saturating(7)
    );
    println!(
        "and {} or {} xor {} not {}",
        big & small,
        big | small,
        big ^ small,
        !big
    );
    println!("neg {} neg min {}", -big, -Saturating(i8::MIN));
    println!("unsigned {}", Saturating(3_u8) - Saturating(5));
    println!("by reference {} {}", &big + big, small - &big);

    let mut level = Saturating(100_u8);
    level += Saturating(200);
    level -= 7;
    level *= &Saturating(2);
    level /= 3;
    level %= Saturating(40);
    level &= 0x3F;
    level |= Saturating(0x80);
    level ^= 1;
    println!("assigned {level}");

    let value = Saturating(-6_i32);
    println!(
        "methods {} {} {} {} {}",
        value.count_ones(),
        value.count_zeros(),
        value.leading_zeros(),
        value.trailing_zeros(),
        value.abs()
    );
    println!(
        "signs {} {} {} {}",
        value.signum(),
        value.is_positive(),
        value.is_negative(),
        Saturating(i32::MIN).abs()
    );
    println!(
        "bits {} {} {} {}",
        Saturating(0x12_u8).rotate_left(4),
        Saturating(0x12_u8).rotate_right(1),
        Saturating(0x1234_u16).swap_bytes(),
        Saturating(1_u8).reverse_bits()
    );
    println!(
        "pow {} {} {}",
        Saturating(3_i16).pow(4),
        Saturating(3_i16).pow(20),
        Saturating(-3_i16).pow(21)
    );
    println!(
        "power of two {} {}",
        Saturating(64_u32).is_power_of_two(),
        Saturating(65_u32).is_power_of_two()
    );
    println!(
        "constants {} {} {}",
        Saturating::<i16>::MIN,
        Saturating::<u64>::MAX,
        Saturating::<u128>::BITS
    );
}

fn formats() {
    let value = Wrapping(-42_i16);
    println!("{value} {value:?} {value:x} {value:#X} {value:o} {value:b}");
    println!("{value:>8}| {value:<8}| {value:^+8}| {value:08}");
    let level = Saturating(200_u8);
    println!("{level} {level:?} {level:#x} {level:#b} {level:#o} {level:5}|");
    println!(
        "{:?}",
        Counters {
            turns: Wrapping(5),
            level: Saturating(-3)
        }
    );
    println!("{:#?}", Some(Wrapping(1_u64)));
    println!("{} {}", shown(Wrapping(9_u8)), shown(Saturating(-9_i8)));
}

fn values() {
    let mut sorted = vec![Wrapping(3_u8), Wrapping(1), Wrapping(2)];
    sorted.sort();
    println!("sorted {sorted:?}");
    println!(
        "compare {} {} {:?}",
        Wrapping(1_u8) < Wrapping(2),
        Saturating(5_i8) == Saturating(5),
        Saturating(1_u8).cmp(&Saturating(0))
    );
    println!(
        "max {} min {}",
        Wrapping(4_u8).max(Wrapping(9)),
        Saturating(4_i8).min(Saturating(-9))
    );
    let seen: HashSet<Wrapping<u32>> = [Wrapping(1), Wrapping(2), Wrapping(1)]
        .into_iter()
        .collect();
    println!("hashed {} {}", seen.len(), seen.contains(&Wrapping(2)));
    let counters = Counters::default();
    let copied = counters;
    println!("default {:?} {}", copied, counters == copied);
    println!(
        "generic {} {} {} {}",
        doubled(Wrapping(200_u8)),
        doubled(Saturating(100_i8)),
        negated(Wrapping(1_u32)),
        negated(Saturating(i64::MIN))
    );

    let wrapped: Wrapping<u8> = [Wrapping(200), Wrapping(100)].into_iter().sum();
    let saturated: Saturating<u8> = [Saturating(200), Saturating(100)].iter().sum();
    let product: Wrapping<u8> = [Wrapping(16), Wrapping(17)].iter().product();
    let held: Saturating<u16> = vec![Saturating(300), Saturating(300)].into_iter().product();
    println!("sums {wrapped} {saturated} products {product} {held}");
    let optional: Option<Wrapping<u8>> = [Some(Wrapping(255)), Some(Wrapping(2))].into_iter().sum();
    println!("optional {optional:?}");
    let made: Vec<Wrapping<u8>> = [250_u8, 7].into_iter().map(Wrapping).collect();
    let pinned: Vec<Saturating<i8>> = [120_i8, 9].into_iter().map(Saturating).collect();
    println!(
        "made {made:?} {} {pinned:?} {}",
        made.iter().sum::<Wrapping<u8>>(),
        pinned
            .iter()
            .fold(Saturating(0), |total, value| total + value)
    );
}

pub fn main() {
    wrapping();
    saturating();
    formats();
    values();
    methods();
}

pub fn panic_case_wrapping_divides_by_zero() {
    let zero = Wrapping(std::hint::black_box(0_u32));
    println!("unreached {}", Wrapping(1_u32) / zero);
}

pub fn panic_case_wrapping_remainder_by_zero() {
    let mut value = Wrapping(9_i64);
    value %= std::hint::black_box(0);
    println!("unreached {value}");
}

#[expect(
    clippy::op_ref,
    reason = "the fixture holds the operators the standard library implements for references"
)]
pub fn panic_case_saturating_divides_by_zero() {
    let zero = Saturating(std::hint::black_box(0_u8));
    println!("unreached {}", &Saturating(1_u8) / zero);
}

pub fn panic_case_saturating_remainder_overflows() {
    let minus_one = Saturating(std::hint::black_box(-1_i8));
    println!("unreached {}", Saturating(i8::MIN) % minus_one);
}

fn methods() {
    let a: i32 = -17;
    let b: i32 = 5;
    println!(
        "{:?} {:?} {:?}",
        a.checked_abs(),
        i32::MIN.checked_abs(),
        a.wrapping_abs()
    );
    println!(
        "{:?} {:?}",
        i32::MIN.overflowing_abs(),
        i32::MIN.saturating_abs()
    );
    println!(
        "{:?} {:?} {:?}",
        a.checked_div(b),
        a.checked_div(0),
        a.checked_rem(b)
    );
    println!("{:?} {:?}", a.checked_neg(), i32::MIN.checked_neg());
    println!(
        "{:?} {:?} {:?}",
        1i32.checked_shl(4),
        1i32.checked_shl(40),
        a.checked_shr(2)
    );
    println!("{:?} {:?}", 3i32.checked_pow(4), 3i32.checked_pow(40));
    println!(
        "{} {} {}",
        a.wrapping_div(b),
        a.wrapping_rem(b),
        i32::MIN.wrapping_neg()
    );
    println!(
        "{} {} {}",
        1i32.wrapping_shl(33),
        a.wrapping_shr(33),
        3i32.wrapping_pow(40)
    );
    println!(
        "{} {} {}",
        i32::MIN.saturating_div(-1),
        a.saturating_neg(),
        3i32.saturating_pow(40)
    );
    println!(
        "{:?} {:?} {:?}",
        i32::MIN.overflowing_div(-1),
        a.overflowing_rem(b),
        a.overflowing_neg()
    );
    println!(
        "{:?} {:?} {:?}",
        1i32.overflowing_shl(33),
        a.overflowing_shr(33),
        3i32.overflowing_pow(40)
    );
    let bits: u32 = 0b1011_0000;
    println!(
        "{} {} {} {}",
        bits.count_zeros(),
        bits.leading_ones(),
        bits.trailing_ones(),
        bits.trailing_zeros()
    );
    println!(
        "{} {} {} {}",
        bits.rotate_left(3),
        bits.rotate_right(3),
        bits.swap_bytes(),
        bits.reverse_bits()
    );
    println!("{} {} {}", a.is_positive(), a.is_negative(), a.abs_diff(b));
    println!(
        "{} {:?} {} {} {}",
        50u32.isqrt(),
        50i32.checked_isqrt(),
        100u32.ilog(3),
        100u32.ilog2(),
        100u32.ilog10()
    );
    println!(
        "{:?} {:?} {:?}",
        0u32.checked_ilog(3),
        0u32.checked_ilog2(),
        0u32.checked_ilog10()
    );
    println!(
        "{:?} {:?}",
        i32::from_str_radix("-ff", 16),
        u8::from_str_radix("zz", 36)
    );
    println!(
        "{:?} {:?} {:?}",
        0x1234_5678u32.to_le_bytes(),
        0x1234_5678u32.to_be_bytes(),
        258u16.to_ne_bytes()
    );
    println!(
        "{} {} {}",
        u32::from_le_bytes([1, 2, 3, 4]),
        u32::from_be_bytes([1, 2, 3, 4]),
        u16::from_ne_bytes([2, 1])
    );
    println!(
        "{} {} {:?} {}",
        64u32.is_power_of_two(),
        65u32.next_power_of_two(),
        u32::MAX.checked_next_power_of_two(),
        5u64.pow(3)
    );
    println!(
        "{} {} {} {} {}",
        12u32.is_multiple_of(4),
        7usize.is_multiple_of(2),
        12u8.is_multiple_of(0),
        0u64.is_multiple_of(0),
        u128::MAX.is_multiple_of(5)
    );
    let x: f64 = 2.5;
    let y: f64 = -0.75;
    println!(
        "{} {} {} {}",
        x.round_ties_even(),
        y.fract(),
        x.cbrt(),
        x.exp()
    );
    println!("{} {} {} {}", x.exp2(), y.exp_m1(), x.ln(), x.ln_1p());
    println!("{} {}", x.log2(), x.log10());
    println!("{} {}", x.sin(), x.cos());
    println!("{} {} {} {}", y.asin(), y.acos(), y.atan(), y.atan2(x));
    println!("{:?} {} {} {}", x.sin_cos(), x.sinh(), x.cosh(), x.tanh());
    println!("{} {} {}", x.asinh(), x.acosh(), y.atanh());
    println!(
        "{} {} {}",
        x.copysign(y),
        x.mul_add(y, 1.0),
        x.clamp(0.0, 1.0)
    );
    #[expect(
        deprecated,
        reason = "the fixture holds `abs_sub`, which Rust deprecates for how it treats a NaN"
    )]
    let differences = (
        x.abs_sub(y),
        y.abs_sub(x),
        f64::NAN.abs_sub(1.0),
        2.5_f32.abs_sub(0.75),
        0.75_f32.abs_sub(f32::NAN),
    );
    println!("{differences:?}");
    println!("{} {} {} {}", x.min(y), x.max(y), x.to_radians(), x.recip());
    println!(
        "{} {} {} {}",
        x.is_infinite(),
        x.is_finite(),
        x.is_normal(),
        f64::MIN_POSITIVE.is_subnormal()
    );
    println!(
        "{} {} {:?}",
        y.is_sign_positive(),
        y.is_sign_negative(),
        x.total_cmp(&y)
    );
    println!(
        "{} {} {}",
        x.to_bits(),
        f64::from_bits(4612811918334230528),
        1.5f32.to_bits()
    );
    println!("{} {} {}", x.abs(), y.signum(), x.powi(3));
    let byte: u8 = b'q';
    println!(
        "{} {} {} {}",
        byte.is_ascii_lowercase(),
        byte.is_ascii_digit(),
        byte.to_ascii_uppercase(),
        byte.eq_ignore_ascii_case(&b'Q')
    );
    println!(
        "{} {} {}",
        byte.is_ascii_punctuation(),
        byte.is_ascii_hexdigit(),
        byte.is_ascii_whitespace()
    );
    let converted: Result<u8, _> = 300i32.try_into();
    let fits: Result<u8, _> = 200i32.try_into();
    println!("{:?} {:?}", converted.is_err(), fits);
    println!("{:?} {:?}", true.then(|| a.pow(2)), false.then_some(4));
    let order = 3.cmp(&4);
    println!(
        "{} {} {} {}",
        order.is_ne(),
        order.is_le(),
        order.reverse().is_gt(),
        order.is_eq()
    );
    println!(
        "{} {}",
        std::cmp::max_by(3, 9, |left: &i32, right: &i32| left.cmp(right)),
        std::cmp::min_by_key(-3, 2, |value: &i32| value.abs())
    );
    let rounded: Vec<f64> = [1.4, 2.6].iter().copied().map(f64::ceil).collect();
    let magnitudes: Vec<i32> = [-1, 2].iter().copied().map(i32::abs).collect();
    println!("{:?} {:?}", rounded, magnitudes);
    casts();
}

/// Each integer as the one of the same width and the other sign, called and handed on.
fn casts() {
    println!(
        "{:?} {:?} {:?}",
        [0_u8, 127, 128, 255].map(u8::cast_signed),
        [i16::MIN, -1, i16::MAX].map(i16::cast_unsigned),
        (u32::MAX.cast_signed(), i32::MIN.cast_unsigned()),
    );
    println!(
        "{:?} {:?} {:?}",
        (u64::MAX.cast_signed(), i64::MIN.cast_unsigned()),
        (u128::MAX.cast_signed(), i128::MIN.cast_unsigned()),
        (usize::MAX.cast_signed(), (-2_isize).cast_unsigned()),
    );
    println!(
        "{:?} {:?}",
        NonZero::new(u16::MAX).map(NonZero::<u16>::cast_signed),
        NonZero::new(-2_i64).map(|held| held.cast_unsigned())
    );
}
