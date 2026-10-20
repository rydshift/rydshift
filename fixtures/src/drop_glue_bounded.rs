//! Destructors of types whose parameters have bounds, which use what the bounds give, wherever
//! the value is dropped: at the end of its scope, in a collection, in a field, in generic code,
//! in a variant. And values with destructors moved out of the standard library's structs: the
//! value of a `Reverse`, an end of a range.

use std::cmp::Reverse;
use std::fmt::{Debug, Display};
use std::ops::Range;

/// Prints its value, through `Display`, when it is dropped.
pub struct Guard<T: Display>(pub T);

impl<T: Display> Drop for Guard<T> {
    fn drop(&mut self) {
        println!("guard {}", self.0);
    }
}

/// A trait of the program's that a destructor uses.
pub trait Describe {
    fn describe(&self) -> String;
}

impl Describe for u8 {
    fn describe(&self) -> String {
        format!("byte {self}")
    }
}

/// Whose `Drop` impl names the type's parameters in another order than the type does.
pub struct Pair<A: Display, B: Debug + Describe> {
    first: A,
    second: B,
}

impl<B: Debug + Describe, A: Display> Drop for Pair<A, B> {
    fn drop(&mut self) {
        println!(
            "pair {} {:?} ({})",
            self.first,
            self.second,
            self.second.describe()
        );
    }
}

/// An enum whose destructor uses its parameter's `Debug`.
pub enum Slot<T: Debug> {
    Empty,
    Full(T),
}

impl<T: Debug> Drop for Slot<T> {
    fn drop(&mut self) {
        match self {
            Slot::Empty => println!("slot empty"),
            Slot::Full(value) => println!("slot {value:?}"),
        }
    }
}

/// Holds a guard of a concrete type, and one of its own parameter.
pub struct Holder<T: Display> {
    fixed: Guard<i32>,
    own: Guard<T>,
}

/// Says when it is dropped.
pub struct Noisy(pub u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn generic_guard<T: Display>(value: T) {
    let _guard = Guard(value);
    println!("generic body");
}

fn generic_holder<T: Display + Clone>(value: T) -> Holder<T> {
    let holder = Holder {
        fixed: Guard(7),
        own: Guard(value),
    };
    println!("holding {} and {}", holder.fixed.0, holder.own.0);
    holder
}

fn reversed(wrapped: Reverse<Noisy>) -> u8 {
    let inner = wrapped.0;
    println!("took the value out");
    inner.0
}

fn destructured(wrapped: Reverse<Noisy>) -> u8 {
    let Reverse(inner) = wrapped;
    inner.0
}

fn range_start(range: Range<Noisy>) -> u8 {
    let start = range.start;
    println!("took the start");
    start.0
}

pub fn main() {
    {
        let _first = Guard("first");
        let _second = Guard(2.5);
        println!("in scope");
    }
    generic_guard('x');
    let guards: Vec<Guard<u32>> = (1..4).map(Guard).collect();
    drop(guards);
    let holder = generic_holder(String::from("own"));
    drop(holder);
    let _pair = Pair {
        first: "one",
        second: 2u8,
    };
    {
        let _full = Slot::Full(vec![1, 2]);
        let _empty: Slot<u8> = Slot::Empty;
    }
    println!("{}", reversed(Reverse(Noisy(1))));
    println!("{}", destructured(Reverse(Noisy(2))));
    println!(
        "{}",
        range_start(Range {
            start: Noisy(3),
            end: Noisy(4),
        })
    );
    println!("end of main");
}
