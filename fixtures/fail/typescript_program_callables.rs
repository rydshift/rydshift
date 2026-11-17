//@ backend: typescript
#![feature(fn_traits, unboxed_closures)]
// A value of the program's that implements a function trait, handed to or given back by generic
// code that takes it as a function inside a range, a field of the standard library's that nothing
// turns in place.

pub struct Adder {
    pub step: u32,
}

impl FnOnce<(u32,)> for Adder {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl FnMut<(u32,)> for Adder {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Adder {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn ranged<F: Fn(u32) -> u32>(start: F, end: F) -> std::ops::Range<F> {
    start..end
}

pub fn given_back_range() -> u32 {
    let steps = ranged(Adder { step: 1 }, Adder { step: 2 });
    //~^ ERROR rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of
    steps.end.step
}

fn applied<F: Fn(u32) -> u32>(steps: std::ops::Range<F>) -> u32 {
    (steps.start)(1)
}

pub fn handed_range() -> u32 {
    applied(Adder { step: 2 }..Adder { step: 3 })
    //~^ ERROR rydshift: a value of the program's that implements a function trait, handed to generic code that takes it as a function inside what no conversion of it is written of
}
