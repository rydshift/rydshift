//@ backend: typescript
#![feature(fn_traits, unboxed_closures)]
// A value of the program's that implements a function trait, handed to or given back by generic
// code that takes it as a function inside a borrow of a cell's value, a guard of the cell's slot.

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

fn borrowed<F: Fn(u32) -> u32>(cell: &std::cell::RefCell<F>) -> std::cell::Ref<'_, F> {
    cell.borrow()
}

pub fn given_back_borrow() -> u32 {
    let cell = std::cell::RefCell::new(Adder { step: 1 });
    let step = borrowed(&cell);
    //~^ ERROR rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of
    step.step
}

fn applied<F: Fn(u32) -> u32>(step: std::cell::Ref<'_, F>) -> u32 {
    (*step)(1)
}

pub fn handed_borrow() -> u32 {
    let cell = std::cell::RefCell::new(Adder { step: 2 });
    applied(cell.borrow())
    //~^ ERROR rydshift: a value of the program's that implements a function trait, handed to generic code that takes it as a function inside what no conversion of it is written of
}
