//! Covers: fixtures::begun_panics.
//! `begin_panic`, which `panic!` of one value is in editions before 2021 and which `panic_any`
//! calls: the value is the payload, written where it is text and as `Box<dyn Any>` otherwise,
//! and the panic is reported where the call is.

use std::panic;

fn caught(run: fn()) {
    match panic::catch_unwind(run) {
        Ok(()) => println!("returned"),
        Err(payload) => match payload.downcast_ref::<String>() {
            Some(text) => println!("caught the string {text}"),
            None => match payload.downcast_ref::<&str>() {
                Some(text) => println!("caught the text {text}"),
                None => println!("caught {:?}", payload.downcast_ref::<u32>()),
            },
        },
    }
}

fn begun_with_a_string() {
    std::rt::begin_panic(String::from("a string"));
}

fn begun_with_text() {
    std::rt::begin_panic("text");
}

fn begun_with_a_number() {
    std::rt::begin_panic(7_u32);
}

pub fn main() {
    panic::set_hook(Box::new(|info| {
        println!(
            "hook at {:?}: {:?}",
            info.location().map(|at| at.line()),
            info.payload_as_str()
        );
    }));
    caught(begun_with_a_string);
    caught(begun_with_text);
    caught(begun_with_a_number);
    drop(panic::take_hook());
}

pub fn panic_case_begin_panic_with_a_string() {
    std::rt::begin_panic(format!("formatted {}", 3));
}

pub fn panic_case_begin_panic_with_a_number() {
    std::rt::begin_panic(5_i64);
}
