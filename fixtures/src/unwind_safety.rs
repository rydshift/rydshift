//! Unwind-safety markers and the wrapper that asserts a value is safe across a caught panic.

use std::future::{Future, ready};
use std::panic::{AssertUnwindSafe, RefUnwindSafe, UnwindSafe, catch_unwind};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Marked(u8);

impl UnwindSafe for Marked {}
impl RefUnwindSafe for Marked {}

fn needs_unwind_safe<Value: UnwindSafe>(value: Value) -> Value {
    value
}

fn needs_ref_unwind_safe<Value: RefUnwindSafe>(value: &Value) -> &Value {
    value
}

fn caught_write() {
    let mut place = 1_u8;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        place = 7;
        panic!("caught after write");
    }));
    println!("caught {} place {place}", outcome.is_err());
    let mut held = 2_u8;
    let wrapped = AssertUnwindSafe(|| {
        held += 3;
        held
    });
    let kept = catch_unwind(wrapped);
    println!("held {:?} {held}", kept.ok());
    let AssertUnwindSafe(inner) = AssertUnwindSafe(|| 4_u8);
    println!("unwrapped {}", inner());
    let again = AssertUnwindSafe(|| 5_u8);
    println!("through deref {} field {}", (*again)(), (again.0)());
}

fn markers() {
    let marked = needs_unwind_safe(Marked(4));
    println!("markers {}", needs_ref_unwind_safe(&marked).0);
}

fn wrapper_values() {
    let mut number = AssertUnwindSafe::<u16>::default();
    *number = 9;
    println!("default {number:?} value {}", *number);

    let mut text = AssertUnwindSafe(String::from("safe"));
    text.push_str(" wrapper");
    println!("deref {} {}", text.len(), text.0);
}

fn wrapped_future() {
    let mut future = AssertUnwindSafe(ready(13_u8));
    let mut context = Context::from_waker(Waker::noop());
    let polled = Pin::new(&mut future).poll(&mut context);
    match polled {
        Poll::Ready(value) => println!("future ready {value}"),
        Poll::Pending => println!("future pending"),
    }
}

pub fn main() {
    caught_write();
    markers();
    wrapper_values();
    wrapped_future();
}
