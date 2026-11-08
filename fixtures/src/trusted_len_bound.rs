//! Explicit `TrustedLen` and `Freeze` bounds, whose markers carry no runtime dictionaries while
//! their values retain the behavior the markers promise.

use std::iter::TrustedLen;
use std::marker::{Freeze, Tuple};

fn counted<Items>(items: Items) -> usize
where
    Items: Iterator + TrustedLen,
{
    items.count()
}

fn frozen<Value: Freeze + Copy>(value: Value) -> (Value, Value) {
    (value, value)
}

fn tuple_bound<Value: Tuple>(_value: Value) -> &'static str {
    "tuple"
}

pub fn main() {
    println!(
        "{} {} {:?} {} {}",
        counted(2_u8..7),
        counted(std::iter::empty::<u16>()),
        frozen(7_u8),
        tuple_bound(()),
        tuple_bound((1_u8, true))
    );
}
