//! Standard runtime values selected through trait bounds.

use std::fmt::{Arguments, Debug, Display};
use std::panic::Location;
use std::task::Waker;

fn cloned<T: Clone>(value: &T) -> T {
    value.clone()
}

fn copied<T: Copy>(value: T) -> T {
    value
}

fn show<T: Debug + Display>(value: T) {
    println!("{value:?} | {value}");
}

fn show_arguments(value: Arguments<'_>) {
    show(copied(value));
    show(cloned(&value));
}

#[track_caller]
fn show_location() {
    let location = Location::caller();
    show(copied(location));
    show(cloned(&location));
}

pub fn main() {
    show_arguments(format_args!("fixed"));
    show_arguments(format_args!("value {}", 7));
    show_location();

    let waker = cloned(Waker::noop());
    waker.wake_by_ref();
    println!("waker cloned");
}
