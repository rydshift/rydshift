//! A value of the program's handed to generic code that makes a trait object of it, whose methods
//! bound it beyond its function trait: by `Debug`, by a trait of the crate's and by `Clone`, each
//! called on the object where the value the caller handed meets the bound.

use std::fmt::Debug;

use super::Adder;
use super::described::Described;

trait Shown<F: Fn(u32) -> u32> {
    fn shown(&self) -> String
    where
        F: Debug;
    fn described(&self) -> String
    where
        F: Described;
    fn cloned_applied(&self, value: u32) -> u32
    where
        F: Clone;
    fn applied(&self, value: u32) -> u32;
}

struct Holder<F>(F);

impl<F: Fn(u32) -> u32> Shown<F> for Holder<F> {
    fn shown(&self) -> String
    where
        F: Debug,
    {
        format!("{:?}", self.0)
    }

    fn described(&self) -> String
    where
        F: Described,
    {
        self.0.described()
    }

    fn cloned_applied(&self, value: u32) -> u32
    where
        F: Clone,
    {
        let cloned = self.0.clone();
        cloned(value)
    }

    fn applied(&self, value: u32) -> u32 {
        (self.0)(value)
    }
}

fn made<F: Fn(u32) -> u32 + 'static>(function: F) -> Box<dyn Shown<F>> {
    Box::new(Holder(function))
}

pub(super) fn made_into_objects() {
    let made = made(Adder { step: 3, calls: 2 });
    println!(
        "{} | {} | {} {}",
        made.shown(),
        made.described(),
        made.cloned_applied(4),
        made.applied(1)
    );
}
