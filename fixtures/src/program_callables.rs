//! A type of the program's that implements the function traits: called as itself, which runs the
//! impl's method, and handed to generic code that calls it as a function.

/// What adds its step to what it is handed, counting its calls.
pub struct Adder {
    pub step: u32,
    pub calls: u32,
}

impl FnOnce<(u32,)> for Adder {
    type Output = u32;

    extern "rust-call" fn call_once(mut self, arguments: (u32,)) -> u32 {
        self.call_mut(arguments)
    }
}

impl FnMut<(u32,)> for Adder {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        self.calls = self.calls.saturating_add(1);
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Adder {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn applied_twice<F: Fn(u32) -> u32>(function: F, value: u32) -> u32 {
    function(function(value))
}

fn applied_counting<F: FnMut(u32) -> u32>(mut function: F, value: u32) -> u32 {
    let first = function(value);
    function(first)
}

pub fn called_directly() {
    let mut adder = Adder { step: 3, calls: 0 };
    println!("{}", adder(4));
    println!("{}", adder.call_mut((5,)));
    println!("calls {}", adder.calls);
}

pub fn handed_to_generic_code() {
    println!("{}", applied_twice(Adder { step: 2, calls: 0 }, 1));
    println!("{}", applied_counting(Adder { step: 10, calls: 0 }, 1));
}

pub fn main() {
    called_directly();
    handed_to_generic_code();
}
