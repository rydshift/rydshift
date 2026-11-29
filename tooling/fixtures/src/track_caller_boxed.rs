//! A `#[track_caller]` closure boxed as a `dyn Fn`, as itself or by generic code that holds it,
//! reports the line of the trait's method, which the vtable's shim hands it; a closure that
//! tracks nothing, boxed the same way, ignores what it is handed.

use std::panic::Location;

fn boxed_of<F: Fn(u8) + 'static>(function: F) -> Box<dyn Fn(u8)> {
    let boxed: Box<dyn Fn(u8)> = Box::new(function);
    boxed(1);
    boxed
}

fn called_through<F: Fn(u8)>(function: &F) {
    let object: &dyn Fn(u8) = function;
    object(2);
}

pub fn main() {
    let tracked = #[track_caller]
    |value: u8| println!("tracked {value} at line {}", Location::caller().line());
    let boxed: Box<dyn Fn(u8)> = Box::new(tracked);
    boxed(3);
    boxed_of(tracked)(4);
    boxed_of(|value| println!("plain {value}"))(5);
    called_through(&tracked);
    called_through(&|value| println!("plain {value}"));
}
