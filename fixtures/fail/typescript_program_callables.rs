//@ backend: typescript
#![feature(fn_traits, unboxed_closures)]
// A value of the program's that implements a function trait, given back by generic code that
// takes it as a function inside an adapter of an iterator, whose items a function of the
// adapter's makes as it steps.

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

fn kept<F: Fn(u32) -> u32>(steps: Vec<F>) -> std::iter::Map<std::vec::IntoIter<F>, fn(F) -> F> {
    steps.into_iter().map(std::convert::identity as fn(F) -> F)
}

pub fn given_back_adapted() -> u32 {
    let mut kept = kept(vec![Adder { step: 1 }]);
    //~^ ERROR rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of
    kept.next().map_or(0, |adder| adder.step)
}

fn applied<F: Fn(u32) -> u32>(mut steps: std::iter::Map<std::vec::IntoIter<F>, fn(F) -> F>) -> u32 {
    steps.next().map_or(0, |step| step(1))
}

pub fn handed_adapted() -> u32 {
    let steps = vec![Adder { step: 2 }]
        .into_iter()
        .map(std::convert::identity as fn(Adder) -> Adder);
    applied(steps)
    //~^ ERROR rydshift: a value of the program's that implements a function trait, handed to generic code that takes it as a function inside what no conversion of it is written of
}
