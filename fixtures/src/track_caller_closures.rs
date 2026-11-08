//! A `#[track_caller]` closure reports where Rust's call of it says: through generic code, an
//! opaque type or a field, where it is called; through a `dyn`, the line of the trait's method,
//! which the vtable's shim hands it.

use std::panic::Location;

fn through_fn<F: Fn(u8)>(function: F) {
    function(1);
}

fn through_fn_mut<F: FnMut(u8)>(mut function: F) {
    function(2);
}

fn answered() -> impl Fn(u8) {
    #[track_caller]
    |value: u8| println!("answered {value} at {}", Location::caller())
}

struct Holder<F> {
    held: F,
}

enum Held<F> {
    Function(F),
}

pub fn main() {
    let tracked = #[track_caller]
    |value: u8| println!("tracked {value} at {}", Location::caller());
    through_fn(tracked);
    through_fn_mut(tracked);
    let boxed: Box<dyn Fn(u8)> = Box::new(tracked);
    boxed(3);
    answered()(4);
    let holder = Holder { held: tracked };
    (holder.held)(5);
    let Held::Function(function) = Held::Function(tracked);
    function(6);
}

/// A standard iterator reports the exact line inside `Map::next` where it calls the closure.
pub fn panic_case_track_caller_map() {
    let tracked = #[track_caller]
    |value: u8| {
        if value == 1 {
            panic!("tracked map");
        }
        value
    };
    let _value = [1].into_iter().map(tracked).next();
}
