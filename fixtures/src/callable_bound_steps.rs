//! A callable bound handed on as a weaker one, `Fn` as `FnMut` or `FnOnce` and `FnMut` as
//! `FnOnce`, by value and by borrow, and the shared pin `as_ref`, `get_ref` and `into_ref` make
//! of a pin of a reference, of a box and of a `&mut`.

use std::pin::Pin;

fn call_mut<G: FnMut() -> u32>(mut function: G) -> u32 {
    function() + function()
}

fn call_once<H: FnOnce() -> u32>(function: H) -> u32 {
    function()
}

fn shared<F: Fn() -> u32>(function: F) -> u32 {
    let first = call_mut(&function);
    let second = call_once(&function);
    first + second + call_mut(function)
}

fn shared_once<F: Fn() -> u32>(function: F) -> u32 {
    call_once(function)
}

fn mutable<F: FnMut() -> u32>(mut function: F) -> u32 {
    call_once(&mut function) + call_once(function)
}

pub fn main() {
    let base = 5;
    println!("{}", shared(|| base + 1));
    println!("{}", shared_once(|| base * 3));
    let mut count = 0;
    println!(
        "{}",
        mutable(|| {
            count += 1;
            count
        })
    );
    println!("{count}");
    let value = 9_u32;
    let pinned: Pin<&u32> = Pin::new(&value);
    let again: Pin<&u32> = pinned.as_ref();
    println!("{}", *again);
    println!("{}", *Pin::get_ref(again));
    let boxed: Pin<Box<String>> = Box::pin(String::from("boxed"));
    let shared_pin: Pin<&String> = boxed.as_ref();
    println!("{}", shared_pin.len());
    let mut held = 7_u32;
    let mutable_pin: Pin<&mut u32> = Pin::new(&mut held);
    println!("{}", *mutable_pin.as_ref());
    println!("{}", *mutable_pin.into_ref());
}
