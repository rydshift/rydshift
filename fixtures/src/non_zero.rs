//! `NonZero`: made of an integer that is not zero, and written, compared, ordered and hashed as
//! the integer it holds, alone, in an option, in a collection and in a type of the crate's.

use std::collections::HashSet;
use std::fmt::Display;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::num::NonZero;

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

pub fn main() {
    made();
    formatted();
    methods();
    compared();
    hashes();
    options();
}

pub fn panic_case_unwrap_zero() {
    let made = NonZero::new(0_u32).unwrap();
    println!("{made}");
}
