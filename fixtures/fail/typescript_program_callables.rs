//@ backend: typescript
#![feature(fn_traits, unboxed_closures)]
// A value of the program's that implements a function trait, handed to or given back by generic
// code that takes it as a function inside an entry of a map, which reaches the map's own slot.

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

fn entered<F: Fn(u32) -> u32>(
    steps: &mut std::collections::HashMap<u32, F>,
) -> std::collections::hash_map::Entry<'_, u32, F> {
    steps.entry(1)
}

pub fn given_back_entry() -> u32 {
    let mut steps = std::collections::HashMap::from([(1, Adder { step: 1 })]);
    let entry = entered(&mut steps);
    //~^ ERROR rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of
    match entry {
        std::collections::hash_map::Entry::Occupied(occupied) => occupied.get().step,
        std::collections::hash_map::Entry::Vacant(_) => 0,
    }
}

fn applied<F: Fn(u32) -> u32>(entry: std::collections::hash_map::Entry<'_, u32, F>) -> u32 {
    match entry {
        std::collections::hash_map::Entry::Occupied(occupied) => occupied.get()(1),
        std::collections::hash_map::Entry::Vacant(_) => 0,
    }
}

pub fn handed_entry() -> u32 {
    let mut steps = std::collections::HashMap::from([(1, Adder { step: 2 })]);
    applied(steps.entry(1))
    //~^ ERROR rydshift: a value of the program's that implements a function trait, handed to generic code that takes it as a function inside what no conversion of it is written of
}
