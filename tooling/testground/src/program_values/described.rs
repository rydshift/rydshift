//! A type of the program's that implements the function traits handed to generic code that bounds
//! it by a trait of the crate's beside its function trait: its constant, its associated type, its
//! methods by reference, by mutable reference and by value giving back another, one that makes a
//! new value, and a default method that reads a supertrait of it; one that is an iterator too,
//! made by its `Default` in generic code; and one bound by operators' traits.

use std::fmt::Debug;
use std::ops::{Add, AddAssign};

use super::Adder;

/// What says what it is.
pub trait Described: Debug {
    const KIND: &'static str;
    type Part: Debug;

    fn described(&self) -> String;
    fn part(&self) -> Self::Part;
    fn bumped(&mut self);
    fn doubled(self) -> Self;
    fn fresh() -> Self;

    fn labelled(&self) -> String {
        format!("{} {self:?}", Self::KIND)
    }
}

impl Described for Adder {
    const KIND: &'static str = "adder";
    type Part = u32;

    fn described(&self) -> String {
        format!("adds {} after {} calls", self.step, self.calls)
    }

    fn part(&self) -> u32 {
        self.step
    }

    fn bumped(&mut self) {
        self.step = self.step.saturating_add(1);
    }

    fn doubled(self) -> Self {
        Adder {
            step: self.step.saturating_mul(2),
            calls: self.calls,
        }
    }

    fn fresh() -> Self {
        Adder { step: 5, calls: 0 }
    }
}

/// What counts up, called or stepped, from its default of none.
#[derive(Debug, Default)]
pub struct Counter {
    pub count: u32,
}

impl FnOnce<()> for Counter {
    type Output = u32;

    extern "rust-call" fn call_once(mut self, arguments: ()) -> u32 {
        self.call_mut(arguments)
    }
}

impl FnMut<()> for Counter {
    extern "rust-call" fn call_mut(&mut self, _arguments: ()) -> u32 {
        self.count = self.count.saturating_add(1);
        self.count
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        (self.count < 4).then(|| {
            self.count = self.count.saturating_add(1);
            self.count
        })
    }
}

impl Add for Adder {
    type Output = Adder;

    fn add(self, other: Adder) -> Adder {
        Adder {
            step: self.step.saturating_add(other.step),
            calls: self.calls.saturating_add(other.calls),
        }
    }
}

impl AddAssign<u32> for Adder {
    fn add_assign(&mut self, step: u32) {
        self.step = self.step.saturating_add(step);
    }
}

fn combined<F: Fn(u32) -> u32 + Add<Output = F>>(first: F, second: F) -> (u32, F) {
    let both = first + second;
    (both(1), both)
}

fn grown<F: Fn(u32) -> u32 + AddAssign<u32>>(mut function: F) -> u32 {
    function += 3;
    function(1)
}

fn counted<F: FnMut() -> u32 + Iterator<Item = u32> + Default>() -> (u32, Vec<u32>) {
    let mut made = F::default();
    let called = made();
    (called, made.collect())
}

fn made_fresh<F: Fn(u32) -> u32 + Described>() -> u32 {
    F::fresh()(2)
}

fn described_and_applied<F: Fn(u32) -> u32 + Described>(mut function: F) -> (String, u32, F) {
    function.bumped();
    let text = format!(
        "{} {} {:?} {}",
        F::KIND,
        function.described(),
        function.part(),
        function.labelled()
    );
    let applied = function(1);
    (text, applied, function.doubled())
}

pub fn bound_by_crate_traits() {
    let (text, applied, back) = described_and_applied(Adder { step: 2, calls: 0 });
    println!("{text}");
    println!("{applied} {back:?} {}", back(1));
    println!("{}", made_fresh::<Adder>());
    println!("{:?}", counted::<Counter>());
}

/// Each bound by an operator's trait beside its function trait: one whose right-hand side and
/// output are its own type, and one that changes it in place.
pub fn bound_by_operators() {
    let (applied, both) = combined(Adder { step: 1, calls: 0 }, Adder { step: 10, calls: 2 });
    println!("{applied} {both:?}");
    println!("{}", grown(Adder { step: 2, calls: 0 }));
}
