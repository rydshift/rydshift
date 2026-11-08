//! Covers: fixtures::non_zero.
//! `NonZero`: made of an integer that is not zero and written, compared, ordered and hashed as
//! the integer it holds, in options, collections and the crate's types; its methods, bounds,
//! conversions between widths and parsing, directly and generically.

use std::collections::HashSet;
use std::fmt::{Debug, Display};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::num::NonZero;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Ticket {
    id: NonZero<u32>,
    seat: u8,
}

fn largest<T: Ord + Copy>(values: &[T]) -> Option<T> {
    values.iter().copied().max()
}

fn shown<T: Display>(value: T) -> String {
    format!("[{value:>5}]")
}

fn cloned<T: Clone>(value: &T) -> T {
    value.clone()
}

fn converted_by<T: From<NonZero<u8>> + Display>(value: NonZero<u8>) -> String {
    format!("{}", T::from(value))
}

fn into_wide<T: Into<u32>>(value: T) -> u32 {
    value.into()
}

fn checked_by<T>(value: u16) -> String
where
    T: TryFrom<u16> + Debug,
    T::Error: Debug,
{
    format!("{:?}", T::try_from(value))
}

fn narrowed_by<T>(value: NonZero<u32>) -> String
where
    T: TryFrom<NonZero<u32>> + Debug,
    T::Error: Debug,
{
    format!("{:?}", T::try_from(value))
}

fn parsed_by<T: FromStr>(text: &str) -> Option<T> {
    text.parse().ok()
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn made() {
    println!("{:?} {:?}", NonZero::new(5_u8), NonZero::new(0_u8));
    let five = NonZero::new(5_u8).unwrap();
    let back: u8 = five.into();
    println!("{} {} {} {}", five, five.get(), back, u8::from(five));
    println!(
        "{:?} {:?}",
        NonZero::<u16>::try_from(7_u16),
        NonZero::<u16>::try_from(0_u16)
    );
    let tried: Result<NonZero<i64>, _> = (-3_i64).try_into();
    let refused: Result<NonZero<i64>, _> = 0_i64.try_into();
    println!("{tried:?} {refused:?}");
    match NonZero::<u8>::try_from(0) {
        Ok(value) => println!("made {value}"),
        Err(error) => println!("refused: {error} [{error:>40}]"),
    }
}

fn formatted() {
    let five = NonZero::new(5_u8).unwrap();
    println!("{five:?} {five:x} {five:#x} {five:>4}|{five:<4}|{five:^5}|{five:04} {five:+}");
    let big = NonZero::new(255_u8).unwrap();
    println!("{big:X} {big:o} {big:b} {big:#b} {big:e} {big:E} {big:>6?}");
    let negative = NonZero::new(-42_i32).unwrap();
    println!("{negative} {negative:?} {negative:x} {negative:>6} {negative:<6}|");
    let wide = NonZero::new(u64::MAX).unwrap();
    println!("{wide} {wide:?} {wide:#X}");
    println!("{} {}", shown(five), shown(negative));
}

fn methods() {
    let five = NonZero::new(5_u8).unwrap();
    println!("{:?} {:?}", five.checked_add(250), five.checked_add(251));
    println!("{} {}", five.saturating_add(100), five.saturating_add(255));
    let fifty_one = NonZero::new(51_u8).unwrap();
    let fifty_two = NonZero::new(52_u8).unwrap();
    println!(
        "{:?} {:?} {} {}",
        five.checked_mul(fifty_one),
        five.checked_mul(fifty_two),
        five.saturating_mul(fifty_one),
        five.saturating_mul(fifty_two)
    );
    println!(
        "{:?} {:?} {} {}",
        NonZero::new(15_u8).unwrap().checked_pow(2),
        NonZero::new(16_u8).unwrap().checked_pow(2),
        NonZero::new(7_u8).unwrap().saturating_pow(3),
        NonZero::new(2_u16).unwrap().saturating_pow(4)
    );
    let eight = NonZero::new(8_u32).unwrap();
    println!(
        "{} {} {} {} {}",
        five.leading_zeros(),
        five.trailing_zeros(),
        eight.trailing_zeros(),
        eight.is_power_of_two(),
        NonZero::new(6_u32).unwrap().is_power_of_two()
    );
    println!(
        "{} {}",
        five.count_ones(),
        NonZero::new(u16::MAX).unwrap().count_ones()
    );
    let thousand = NonZero::new(1000_u32).unwrap();
    println!(
        "{} {} {} {:?} {:?}",
        thousand.ilog2(),
        thousand.ilog10(),
        NonZero::new(99_u32).unwrap().isqrt(),
        five.checked_next_power_of_two(),
        NonZero::new(200_u8).unwrap().checked_next_power_of_two()
    );
    let negative = NonZero::new(-42_i32).unwrap();
    let lowest = NonZero::new(i8::MIN).unwrap();
    println!(
        "{} {} {} {} {}",
        negative.leading_zeros(),
        negative.trailing_zeros(),
        negative.is_negative(),
        negative.is_positive(),
        negative.unsigned_abs()
    );
    println!(
        "{:?} {:?} {} {} {:?}",
        negative.checked_abs(),
        lowest.checked_abs(),
        lowest.wrapping_abs(),
        lowest.saturating_abs(),
        lowest.overflowing_abs()
    );
    println!(
        "{:?} {:?} {} {} {:?}",
        negative.checked_neg(),
        lowest.checked_neg(),
        lowest.wrapping_neg(),
        lowest.saturating_neg(),
        lowest.overflowing_neg()
    );
}

fn compared() {
    let five = NonZero::new(5_u8).unwrap();
    let big = NonZero::new(255_u8).unwrap();
    let again = cloned(&five);
    println!(
        "{} {} {} {} {:?} {:?}",
        five < big,
        five == again,
        five != big,
        big >= five,
        five.cmp(&big),
        big.partial_cmp(&five)
    );
    println!(
        "{} {} {}",
        five.max(big),
        five.min(big),
        NonZero::new(9_u8)
            .unwrap()
            .clamp(five, NonZero::new(7_u8).unwrap())
    );
    let mut values: Vec<NonZero<u32>> = [9_u32, 3, 7, 1]
        .into_iter()
        .map(|value| NonZero::new(value).unwrap())
        .collect();
    values.sort();
    println!(
        "{values:?} {:?} {:?}",
        values.iter().max(),
        largest(&values)
    );
    values.reverse();
    println!("{values:?}");
    let mut tickets = vec![
        Ticket {
            id: NonZero::new(12).unwrap(),
            seat: 4,
        },
        Ticket {
            id: NonZero::new(3).unwrap(),
            seat: 9,
        },
        Ticket {
            id: NonZero::new(12).unwrap(),
            seat: 1,
        },
    ];
    tickets.sort();
    println!("{tickets:?}");
    let first = cloned(&tickets[0]);
    println!("{} {}", first == tickets[0], first == tickets[1]);
    tickets.push(Ticket {
        id: NonZero::new(40).unwrap(),
        seat: 0,
    });
    println!("{:?}", largest(&tickets));
}

fn hashes() {
    let five = NonZero::new(5_u8).unwrap();
    println!("{}", hashed(&five) == hashed(&5_u8));
    let mut seen: HashSet<NonZero<u16>> = HashSet::new();
    for value in [3_u16, 5, 3, 9, 5] {
        seen.insert(NonZero::new(value).unwrap());
    }
    let mut listed: Vec<u16> = seen.iter().map(|value| value.get()).collect();
    listed.sort();
    println!(
        "{} {listed:?} {} {}",
        seen.len(),
        seen.contains(&NonZero::new(9).unwrap()),
        seen.contains(&NonZero::new(4).unwrap())
    );
}

fn options() {
    let maybe: Option<NonZero<u8>> = NonZero::new(3);
    let none: Option<NonZero<u8>> = NonZero::new(0);
    println!(
        "{maybe:?} {none:?} {} {}",
        maybe.map_or(0, |value| value.get()),
        none.map_or(0, |value| value.get())
    );
    println!("{} {}", maybe == NonZero::new(3), maybe == none);
    if let Some(value) = maybe {
        println!("held {value}");
    }
    let doubled: Vec<Option<NonZero<u8>>> = [0_u8, 1, 2]
        .into_iter()
        .map(|value| NonZero::new(value * 2))
        .collect();
    println!("{doubled:?}");
}

fn bounds() {
    println!(
        "{} {} {} {}",
        NonZero::<u8>::MIN,
        NonZero::<u8>::MAX,
        NonZero::<i8>::MIN,
        NonZero::<i8>::MAX
    );
    println!(
        "{} {:?} {} {}",
        NonZero::<u64>::MAX,
        NonZero::<i32>::MIN,
        NonZero::<u16>::MIN.get(),
        NonZero::<i128>::MAX
    );
    let lowest = NonZero::<i64>::MIN;
    println!(
        "{:?} {} {:?} {:?}",
        lowest.checked_neg(),
        lowest.unsigned_abs(),
        NonZero::<u16>::MAX.checked_add(1),
        NonZero::<u8>::MIN.checked_mul(NonZero::<u8>::MAX)
    );
}

fn absolute() {
    let negative = NonZero::new(-42_i32).unwrap();
    let positive = NonZero::new(7_i8).unwrap();
    println!(
        "{} {} {} {}",
        negative.abs(),
        positive.abs(),
        NonZero::new(-1_i64).unwrap().abs(),
        NonZero::<i16>::MAX.abs()
    );
    println!(
        "{} {} {:?}",
        NonZero::<i8>::MIN.wrapping_abs(),
        NonZero::<i128>::MIN.unsigned_abs(),
        NonZero::<i8>::MIN.overflowing_neg()
    );
    println!("{} {} {}", -negative, -positive, -NonZero::<i8>::MAX);
}

fn quotients() {
    let three = NonZero::new(3_u32).unwrap();
    println!(
        "{} {} {} {}",
        10 / three,
        10 % three,
        u32::MAX / three,
        2 % three
    );
    let mut total = 100_u8;
    total /= NonZero::new(7_u8).unwrap();
    println!("{total}");
    total %= NonZero::new(5_u8).unwrap();
    println!("{total}");
    let one = NonZero::<u64>::MIN;
    let max = NonZero::<u64>::MAX;
    let two = NonZero::new(2_u16).unwrap();
    println!(
        "{} {} {} {}",
        one.div_ceil(max),
        max.div_ceil(one),
        NonZero::new(7_u16).unwrap().div_ceil(two),
        NonZero::new(8_u16).unwrap().div_ceil(two)
    );
    println!(
        "{} {} {} {} {}",
        one.midpoint(NonZero::new(4).unwrap()),
        max.midpoint(max),
        max.midpoint(one),
        NonZero::new(254_u8).unwrap().midpoint(NonZero::<u8>::MAX),
        NonZero::new(9_usize)
            .unwrap()
            .div_ceil(NonZero::new(4).unwrap())
    );
}

fn values_ored() {
    let four = NonZero::new(4_u8).unwrap();
    let one = NonZero::new(1_u8).unwrap();
    println!("{} {} {}", four | one, four | 2_u8, 8_u8 | four);
    let mut flags = NonZero::new(16_u32).unwrap();
    flags |= NonZero::new(1).unwrap();
    flags |= 6_u32;
    println!("{flags} {:?}", NonZero::new(-128_i8).unwrap() | 1_i8);
}

fn widths() {
    let small = NonZero::new(200_u8).unwrap();
    let wide: NonZero<u32> = small.into();
    let signed = NonZero::<i16>::from(small);
    println!("{wide} {signed} {}", NonZero::<u64>::from(wide));
    let big = NonZero::new(300_u16).unwrap();
    let fits = NonZero::new(255_u16).unwrap();
    println!(
        "{:?} {:?}",
        NonZero::<u8>::try_from(big),
        NonZero::<u8>::try_from(fits)
    );
    let negative = NonZero::new(-5_i32).unwrap();
    let unsigned: Result<NonZero<u32>, _> = negative.try_into();
    println!(
        "{unsigned:?} {:?}",
        NonZero::<i8>::try_from(NonZero::new(-128_i64).unwrap())
    );
    if let Err(error) = NonZero::<u8>::try_from(big) {
        println!("{error} [{error:>40}]");
    }
}

fn parsed() {
    println!(
        "{:?} {:?}",
        "42".parse::<NonZero<u8>>(),
        "0".parse::<NonZero<u8>>()
    );
    println!(
        "{:?} {:?} {:?}",
        "+000".parse::<NonZero<i32>>(),
        "-7".parse::<NonZero<i64>>(),
        "256".parse::<NonZero<u8>>()
    );
    println!(
        "{:?} {:?} {:?}",
        "".parse::<NonZero<u16>>(),
        "-0".parse::<NonZero<u32>>(),
        "-0".parse::<NonZero<i8>>()
    );
    if let Err(error) = "0".parse::<NonZero<u64>>() {
        println!("{error} [{error:>40}]");
    }
    println!("{:?}", NonZero::<u32>::from_str("17"));
    let read: Result<Vec<NonZero<u16>>, _> = ["3", "1", "0"]
        .iter()
        .map(|text| text.parse::<NonZero<u16>>())
        .collect();
    println!("{read:?}");
}

fn handed() {
    let small = NonZero::new(200_u8).unwrap();
    println!(
        "{} {} {}",
        converted_by::<u8>(small),
        converted_by::<NonZero<u64>>(small),
        converted_by::<NonZero<i16>>(small)
    );
    println!(
        "{} {}",
        into_wide(NonZero::new(70_000_u32).unwrap()),
        into_wide(9_u32)
    );
    println!(
        "{} {} {}",
        checked_by::<NonZero<u16>>(0),
        checked_by::<NonZero<u16>>(9),
        checked_by::<u8>(300)
    );
    println!(
        "{} {}",
        narrowed_by::<NonZero<u8>>(NonZero::new(256).unwrap()),
        narrowed_by::<NonZero<u16>>(NonZero::new(65_535).unwrap())
    );
    println!(
        "{:?} {:?} {:?}",
        parsed_by::<NonZero<u8>>("12"),
        parsed_by::<NonZero<u8>>("0"),
        parsed_by::<NonZero<i64>>("-9")
    );
}

fn values() {
    made();
    formatted();
    methods();
    compared();
    hashes();
    options();
    bounds();
    absolute();
    quotients();
    values_ored();
    widths();
    parsed();
    handed();
}

pub fn panic_case_unwrap_zero() {
    let made = NonZero::new(0_u32).unwrap();
    println!("{made}");
}

pub fn panic_case_abs_of_min() {
    let lowest = NonZero::<i8>::MIN;
    println!("{}", lowest.abs());
}

pub fn panic_case_neg_of_min() {
    let lowest = NonZero::<i32>::MIN;
    println!("{}", -lowest);
}

pub fn panic_case_parse_zero() {
    let parsed: NonZero<u8> = "0".parse().unwrap();
    println!("{parsed}");
}

pub fn panic_case_narrowed_past_max() {
    let wide = NonZero::new(256_u16).unwrap();
    let narrow = NonZero::<u8>::try_from(wide).unwrap();
    println!("{narrow}");
}
pub fn main() {
    values();
}
