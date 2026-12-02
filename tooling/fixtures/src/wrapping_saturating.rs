//! `num::Wrapping` and `num::Saturating`: every operator of each, by value and by reference, the
//! compound assignments with a wrapper and with the integer on the right, the field read,
//! written and borrowed, patterns, every format, comparisons, hashing, `Default`, sums and
//! products, `Saturating`'s own methods and constants, generic code handed one, and each made by
//! its constructor named as a function.

use std::collections::HashSet;
use std::fmt::Display;
use std::num::{Saturating, Wrapping};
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
