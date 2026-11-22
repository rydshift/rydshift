//! A type of the program's that implements the function traits held by a type that declares the
//! bound itself, its impls plain or generic: built, called through the holder's method and as
//! itself, its fields read and written in place, and moved out of the holder; and one that is
//! `Copy`, given back by generic code bounded by `Copy` and written by its other bounds.

use std::fmt::Debug;

use super::Adder;

/// What scales what it is handed by its factor, by impls generic at the factor's type.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scaled<T> {
    pub factor: T,
}

impl<T: Copy + Into<u32>> FnOnce<(u32,)> for Scaled<T> {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        self.call(arguments)
    }
}

impl<T: Copy + Into<u32>> FnMut<(u32,)> for Scaled<T> {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        self.call(arguments)
    }
}

impl<T: Copy + Into<u32>> Fn<(u32,)> for Scaled<T> {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_mul(self.factor.into())
    }
}

/// What holds a function it applies, bounded by the trait it calls it by.
pub struct Bounded<F: FnMut(u32) -> u32> {
    pub label: &'static str,
    pub step: F,
}

impl<F: FnMut(u32) -> u32> Bounded<F> {
    fn applied(&mut self, value: u32) -> u32 {
        (self.step)(value)
    }
}

pub fn held_by_bounded() {
    let mut bounded = Bounded {
        label: "bounded",
        step: Adder { step: 4, calls: 0 },
    };
    println!("{} {}", bounded.applied(1), bounded.applied(2));
    println!(
        "{} {} {:?}",
        bounded.label, bounded.step.calls, bounded.step
    );
    bounded.step.step = 40;
    bounded.step.calls = 0;
    println!("{} {}", (bounded.step)(1), bounded.applied(1));
    println!("{}", bounded.step.calls);
    let Bounded { step, label } = bounded;
    println!("{label} {} {}", step.step, step(2));
    let mut scaled = Bounded {
        label: "scaled",
        step: Scaled { factor: 3_u8 },
    };
    println!("{} {}", scaled.applied(5), scaled.step.factor);
    scaled.step.factor = 7;
    println!("{} {:?}", scaled.applied(5), scaled.step);
}

fn copied_back<F: Fn(u32) -> u32 + Copy>(function: F) -> (u32, F) {
    (function(2), function)
}

fn replaced<F: Fn(u32) -> u32 + Copy>(place: &mut F, other: F) -> u32 {
    let before = place(1);
    *place = other;
    before.saturating_add(place(1))
}

fn written_by_debug<F: Fn(u32) -> u32 + Copy + Debug>(function: F) -> String {
    format!("{function:?} {}", function(3))
}

/// Each `Copy`, handed to generic code bounded by `Copy` that gives it back, writes another in
/// its place, and writes it by its `Debug`.
pub fn copied_through_generic_code() {
    let (applied, back) = copied_back(Scaled { factor: 4_u8 });
    println!("{applied} {}", back.factor);
    let mut place = Scaled { factor: 2_u16 };
    println!(
        "{} {}",
        replaced(&mut place, Scaled { factor: 5 }),
        place.factor
    );
    println!("{}", written_by_debug(Scaled { factor: 6_u8 }));
}
