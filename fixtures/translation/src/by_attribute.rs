//! A module its attribute sets to `checked`: its functions, its impls' methods and the records
//! of its operator impls overflow as checked arithmetic does.

use std::ops::Add;

#[derive(Clone, Copy, Debug)]
pub struct Meters(pub u16);

impl Add for Meters {
    type Output = Meters;

    fn add(self, other: Meters) -> Meters {
        Meters(self.0 + other.0)
    }
}

impl Meters {
    pub fn doubled(self) -> Meters {
        Meters(self.0 * 2)
    }
}

/// The sum of a list of meters, through `Add`.
pub fn total(parts: &[Meters]) -> Meters {
    parts.iter().copied().fold(Meters(0), Add::add)
}

/// `value` negated, which overflows at `i8::MIN`.
pub fn negated(value: i8) -> i8 {
    -value
}

pub fn main() {
    println!("{:?}", total(&[Meters(60_000), Meters(5_535)]));
    println!("{:?}", Meters(32_767).doubled());
    println!("{}", negated(-127));
}

pub fn panic_case_total() {
    println!("{:?}", total(&[Meters(60_000), Meters(5_536)]));
}

pub fn panic_case_doubled() {
    println!("{:?}", Meters(32_768).doubled());
}

pub fn panic_case_negated() {
    println!("{}", negated(i8::MIN));
}
