//! Const parameters of every scalar type and of a string, given values that are negative, at the
//! edges of their type, wide and not numbers at all, plus a standard-library ADT const.

use std::mem::Assume;

struct Scaled<const FACTOR: i8>;

impl<const FACTOR: i8> Scaled<FACTOR> {
    fn apply(&self, value: i32) -> i32 {
        value * i32::from(FACTOR)
    }
}

fn byte<const N: u8>() -> u8 {
    N
}

fn signed<const N: i16>() -> i16 {
    N
}

fn wide<const N: u64>() -> u64 {
    N
}

fn widest<const N: i128>() -> i128 {
    N
}

fn flag<const ON: bool>() -> &'static str {
    if ON { "on" } else { "off" }
}

fn letter<const C: char>() -> char {
    C
}

fn text<const TEXT: &'static str>() -> &'static str {
    TEXT
}

fn forwarded<const N: u8>() -> u16 {
    u16::from(byte::<N>()) + 1
}

fn assumed<const ASSUMPTIONS: Assume>() -> (bool, bool, bool, bool) {
    (
        ASSUMPTIONS.alignment,
        ASSUMPTIONS.lifetimes,
        ASSUMPTIONS.safety,
        ASSUMPTIONS.validity,
    )
}

pub fn main() {
    println!("{} {} {}", byte::<3>(), byte::<255>(), forwarded::<255>());
    println!("{} {}", signed::<{ -32768 }>(), signed::<7>());
    println!("{} {}", wide::<{ u64::MAX }>(), widest::<{ i128::MIN }>());
    println!("{} {}", flag::<true>(), flag::<false>());
    println!("{} {}", letter::<'z'>(), letter::<'\u{1f980}'>());
    println!("{} {}", text::<"hello">(), text::<"🦀 shift">());
    println!("{} {}", Scaled::<{ -3 }>.apply(5), Scaled::<127>.apply(2));
    println!("{:?}", assumed::<{ Assume::SAFETY }>());
}
