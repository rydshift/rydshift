//! Const arguments that are values of the crate's types, tuples and arrays of values, and
//! references: a string held in a struct, a slice and a reference to a scalar.

use std::marker::ConstParamTy;

#[derive(PartialEq, Eq, ConstParamTy, Debug, Clone, Copy)]
pub enum Mode {
    Fast,
    Careful(u8),
}

#[derive(PartialEq, Eq, ConstParamTy, Debug, Clone, Copy)]
pub struct Limits {
    low: i32,
    high: i32,
}

fn moded<const MODE: Mode>() -> String {
    match MODE {
        Mode::Fast => String::from("fast"),
        Mode::Careful(level) => format!("careful {level}"),
    }
}

fn clamped<const LIMITS: Limits>(value: i32) -> i32 {
    value.clamp(LIMITS.low, LIMITS.high)
}

fn paired<const PAIR: (u8, bool)>() -> String {
    format!("{PAIR:?}")
}

fn listed<const LIST: [u8; 3]>() -> u32 {
    LIST.iter().map(|value| u32::from(*value)).sum()
}

#[derive(PartialEq, Eq, ConstParamTy)]
pub struct Named {
    name: &'static str,
    level: u8,
}

fn named<const NAMED: Named>() -> String {
    format!("{} {}", NAMED.name, NAMED.level)
}

fn summed<const BYTES: &'static [u8]>() -> usize {
    BYTES.iter().map(|byte| usize::from(*byte)).sum::<usize>() + BYTES.len()
}

fn pointed<const POINTED: &'static u8>() -> u8 {
    *POINTED
}

fn shown<const MODE: Mode>() -> String {
    format!("{MODE:?} {}", moded::<MODE>())
}

pub fn main() {
    println!(
        "{} {}",
        moded::<{ Mode::Fast }>(),
        moded::<{ Mode::Careful(3) }>()
    );
    println!(
        "{} {}",
        clamped::<{ Limits { low: 0, high: 10 } }>(42),
        clamped::<{ Limits { low: -5, high: 5 } }>(-9)
    );
    println!(
        "{} {}",
        paired::<{ (7, true) }>(),
        listed::<{ [1, 2, 3] }>()
    );
    println!("{}", shown::<{ Mode::Careful(9) }>());
    println!(
        "{}",
        named::<
            {
                Named {
                    name: "deep",
                    level: 4,
                }
            },
        >()
    );
    println!("{} {}", summed::<{ &[1, 2, 3] }>(), summed::<{ &[] }>());
    println!("{}", pointed::<{ &7 }>());
}
