// What the resolver has no form for among the standard library's values and the language's:
// a `Cow` of values that are not `Copy`, an address matched by its variants, `?` on a value
// whose `Try` is not one the translation makes, a trait object held in a struct of the crate
// with a destructor, and a standard function with no form taken as a value.

use std::borrow::Cow;
use std::ops::ControlFlow;

pub trait Show {
    fn show(&self) -> u8;
}

impl Show for u8 {
    fn show(&self) -> u8 {
        *self
    }
}

pub struct Wrap<T: ?Sized>(pub T);

pub fn names(names: Cow<'_, [String]>) -> usize {
//~^ ERROR rydshift: a `Cow` of anything but `str` or a slice of `Copy` values is not supported
    names.len()
    //~^ ERROR rydshift: a `Cow` of anything but `str` or a slice of `Copy` values is not supported
    //~^^ ERROR rydshift: a `Cow` of anything but `str` or a slice of `Copy` values is not supported
}

pub fn version(address: std::net::IpAddr) -> u8 {
//~^ ERROR rydshift: the type `std::net::IpAddr` is not supported
    match address {
    //~^ ERROR rydshift: the type `std::net::IpAddr` is not supported
        std::net::IpAddr::V4(_) => 4,
        //~^ ERROR rydshift: this standard-library pattern is not supported
        std::net::IpAddr::V6(_) => 6,
        //~^ ERROR rydshift: this standard-library pattern is not supported
    }
}

pub fn flow(value: ControlFlow<u8, u8>) -> ControlFlow<u8, u8> {
//~^ ERROR rydshift: the type `std::ops::ControlFlow<u8, u8>` is not supported
//~^^ ERROR rydshift: the type `std::ops::ControlFlow<u8, u8>` is not supported
//~^^^ ERROR rydshift: the type `std::ops::ControlFlow<u8, u8>` is not supported
    let inner = value?;
    //~^ ERROR rydshift: `?` on `std::ops::ControlFlow<u8, u8>` is not supported
    ControlFlow::Continue(inner)
    //~^ ERROR rydshift: the constructor `std::ops::ControlFlow::Continue` is not supported
}

pub fn wrapped() -> u8 {
    let shown: Box<Wrap<dyn Show>> = Box::new(Wrap(1u8));
    //~^ ERROR rydshift: a trait object held in `Wrap<dyn Show>` is not supported
    shown.0.show()
}

impl<T: ?Sized> Drop for Wrap<T> {
    fn drop(&mut self) {}
}

pub fn process() -> u32 {
    let id = std::process::id;
    //~^ ERROR rydshift: `std::process::id` is not supported
    id()
    //~^ ERROR rydshift: `std::process::id` is not supported
}

