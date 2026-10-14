// What the resolver has no form for among the standard library's values and the language's:
// a `Cow` of bytes, an entry matched by its variants, a closure that moves part of a value
// with a destructor, a trait object of no trait of its own, one held in a struct of the crate,
// a platform constant, a standard function as a value, an inline constant that is not a
// scalar, and `PhantomData` formatted in generic code.

use std::borrow::Cow;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::marker::PhantomData;

pub struct Noisy(pub u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub struct Pair {
    pub first: Noisy,
    pub second: Noisy,
}

pub trait Show {
    fn show(&self) -> u8;
}

impl Show for u8 {
    fn show(&self) -> u8 {
        *self
    }
}

pub struct Wrap<T: ?Sized>(pub T);

pub fn bytes(bytes: Cow<'_, [u8]>) -> usize {
//~^ ERROR rydshift: a `Cow` of anything but `str` is not supported
    bytes.len()
    //~^ ERROR rydshift: a `Cow` of anything but `str` is not supported
    //~^^ ERROR rydshift: a `Cow` of anything but `str` is not supported
}

pub fn entry() -> bool {
    let mut map: HashMap<u8, u8> = HashMap::new();
    match map.entry(1) {
        Entry::Occupied(_) => true,
        //~^ ERROR rydshift: this standard-library pattern is not supported
        Entry::Vacant(_) => false,
        //~^ ERROR rydshift: this standard-library pattern is not supported
    }
}

pub fn captured(pair: Pair) -> u8 {
    let first = move || pair.first;
    //~^ ERROR rydshift: a closure that takes part of a value with a destructor is not supported
    first().0 + pair.second.0
}

pub fn sendable() -> Box<dyn Send> {
//~^ ERROR rydshift: the type `dyn std::marker::Send` is not supported
    Box::new(1u8)
    //~^ ERROR rydshift: trait object has no principal trait
    //~^^ ERROR rydshift: the type `dyn std::marker::Send` is not supported
}

pub fn wrapped() -> u8 {
    let shown: Box<Wrap<dyn Show>> = Box::new(Wrap(1u8));
    //~^ ERROR rydshift: a trait object held in `Wrap<dyn Show>` is not supported
    shown.0.show()
}

pub fn platform() -> &'static str {
    std::env::consts::OS
    //~^ ERROR rydshift: the constant `std::env::consts::OS` is not supported
}

pub fn process() -> u32 {
    let id = std::process::id;
    //~^ ERROR rydshift: `std::process::id` as a function value is not supported
    id()
    //~^ ERROR rydshift: `std::process::id` is not supported
}

pub fn constant_block() -> String {
    const { String::new() }
    //~^ ERROR rydshift: a constant block whose value is not a number, a `bool` or a `char` is not supported
}

pub fn marked<T>(marker: PhantomData<T>) -> String {
    format!("{marker:?}")
    //~^ ERROR rydshift: formatting `PhantomData<T>` writes the name of `T`, which generic code is not given
}
