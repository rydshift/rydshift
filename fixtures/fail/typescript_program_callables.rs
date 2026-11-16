//@ backend: typescript
#![feature(fn_traits, unboxed_closures)]
// A value of the program's that implements a function trait, given back inside an `Rc` by generic
// code that takes it as a function: the allocation is shared with whatever else holds it, which
// no conversion of it can reach.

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

fn kept<F: Fn(u32) -> u32>(step: F) -> std::rc::Rc<F> {
    std::rc::Rc::new(step)
}

pub fn given_back_shared() -> u32 {
    let kept = kept(Adder { step: 1 });
    //~^ ERROR rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of
    kept.step
}
