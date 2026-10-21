// What the resolver has no form for among the standard library's values and the language's:
// a `Cow` of bytes, an address matched by its variants, a trait object held in a struct of the
// crate with a destructor, a platform constant, a standard function with no form taken as a
// value, and an inline constant that is not a scalar.

use std::borrow::Cow;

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

pub fn wrapped() -> u8 {
    let shown: Box<Wrap<dyn Show>> = Box::new(Wrap(1u8));
    //~^ ERROR rydshift: a trait object held in `Wrap<dyn Show>` is not supported
    shown.0.show()
}

impl<T: ?Sized> Drop for Wrap<T> {
    fn drop(&mut self) {}
}

pub fn platform() -> &'static str {
    std::env::consts::OS
    //~^ ERROR rydshift: the constant `std::env::consts::OS` is not supported
}

pub fn process() -> u32 {
    let id = std::process::id;
    //~^ ERROR rydshift: `std::process::id` is not supported
    id()
    //~^ ERROR rydshift: `std::process::id` is not supported
}

pub fn constant_block() -> String {
    const { String::new() }
    //~^ ERROR rydshift: a constant block whose value is not a number, a `bool` or a `char` is not supported
}

