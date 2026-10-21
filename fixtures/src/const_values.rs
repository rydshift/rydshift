//! Const arguments that are values of the crate's types, and tuples and arrays of values.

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
}
