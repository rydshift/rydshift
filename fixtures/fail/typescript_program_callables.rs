//@ backend: typescript
#![feature(fn_traits, unboxed_closures)]
// A value of the program's that implements a function trait, in a vector generic code borrows
// mutably and takes the elements of as functions: a vector of the functions made of each is a
// vector of its own, which what the callee changes would not reach, and no view of it is written;
// and one given back inside an `Rc`, whose allocation no conversion of is written.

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

fn applied_each<F: Fn(u32) -> u32>(steps: &mut Vec<F>) -> u32 {
    steps.iter().fold(0, |sum, step| sum.saturating_add(step(1)))
}

pub fn borrowed_mutably() -> u32 {
    let mut steps = vec![Adder { step: 1 }];
    applied_each(&mut steps)
    //~^ ERROR rydshift: a value of the program's that implements a function trait, handed to generic code that takes it as a function inside what no conversion of it is written of
}

fn kept<F: Fn(u32) -> u32>(step: F) -> std::rc::Rc<F> {
    std::rc::Rc::new(step)
}

pub fn given_back_shared() -> u32 {
    let kept = kept(Adder { step: 1 });
    //~^ ERROR rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of
    kept.step
}
