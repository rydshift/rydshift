//! A `#[track_caller]` function as a value reports where Rust's call of it says: a call of the
//! function held in a local, where it is called; through a bound, a `dyn` or an `impl` of the
//! `Fn` family, the line of that trait's method; through a function pointer, its definition. A
//! method of a trait whose impl tracks its caller does the same.

use std::panic::Location;

#[track_caller]
fn tracked(value: u8) -> u8 {
    println!("tracked {value} at {}", Location::caller());
    value
}

fn through_fn<F: Fn(u8) -> u8>(function: F) -> u8 {
    function(1)
}

fn through_fn_mut<F: FnMut(u8) -> u8>(mut function: F) -> u8 {
    function(2)
}

fn through_fn_once<F: FnOnce(u8) -> u8>(function: F) -> u8 {
    function(3)
}

fn answered() -> impl Fn(u8) -> u8 {
    tracked
}

fn returned(early: bool) -> impl FnMut(u8) -> u8 {
    if early {
        return tracked;
    }
    tracked
}

trait Tally {
    fn tally(&self, value: u8) -> u8;
}

struct Counter;

impl Tally for Counter {
    #[track_caller]
    fn tally(&self, value: u8) -> u8 {
        println!("tally {value} at {}", Location::caller());
        value
    }
}

fn tallied<F: Fn(&Counter, u8) -> u8>(function: F) -> u8 {
    function(&Counter, 9)
}

struct Holder<F> {
    held: F,
}

fn through_holder<F: Fn(u8) -> u8>(holder: Holder<F>) -> u8 {
    (holder.held)(14)
}

pub fn main() {
    let held = tracked;
    held(0);
    through_fn(held);
    through_fn_mut(held);
    through_fn_once(held);
    through_fn(tracked);
    let boxed: Box<dyn Fn(u8) -> u8> = Box::new(held);
    boxed(4);
    let once: Box<dyn FnOnce(u8) -> u8> = Box::new(tracked);
    once(5);
    let borrowed: &dyn Fn(u8) -> u8 = &held;
    borrowed(6);
    let mut again = tracked;
    let changed: &mut dyn FnMut(u8) -> u8 = &mut again;
    changed(7);
    answered()(8);
    returned(true)(10);
    returned(false)(11);
    let pointer: fn(u8) -> u8 = held;
    pointer(12);
    tallied(<Counter as Tally>::tally);
    let method = <Counter as Tally>::tally;
    method(&Counter, 13);
    tallied(method);
    through_holder(Holder { held: tracked });
}
