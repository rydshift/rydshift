//! Unwind-safety markers and the wrapper that asserts a value is safe across a caught panic,
//! made by its constructor named as a function too.

use std::future::{Future, ready};
use std::ops::{Deref, DerefMut};
use std::panic::{AssertUnwindSafe, RefUnwindSafe, UnwindSafe, catch_unwind};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Marked(u8);

impl UnwindSafe for Marked {}
impl RefUnwindSafe for Marked {}

struct PrintedDrop(String);

impl Drop for PrintedDrop {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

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

    let asserted: Vec<AssertUnwindSafe<u8>> = [4_u8, 5].into_iter().map(AssertUnwindSafe).collect();
    println!("asserted {asserted:?}");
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

fn call_deref<Wrapped, Callable>(wrapped: &Wrapped, input: u8) -> u8
where
    Wrapped: Deref<Target = Callable>,
    Callable: Fn(u8) -> u8,
{
    wrapped(input)
}

fn call_deref_mut<Wrapped, Callable>(wrapped: &mut Wrapped, input: u8) -> u8
where
    Wrapped: DerefMut<Target = Callable>,
    Callable: FnMut(u8) -> u8,
{
    wrapped(input)
}

fn increment(input: u8) -> u8 {
    input + 1
}

fn wrapped_functions_in_generic_code() {
    let closure = AssertUnwindSafe(|input: u8| input + 2);
    println!("generic closure deref {}", call_deref(&closure, 3));

    let mut closure_mut = AssertUnwindSafe(|input: u8| input + 3);
    println!(
        "generic closure deref mut {}",
        call_deref_mut(&mut closure_mut, 3)
    );

    let function = AssertUnwindSafe(increment as fn(u8) -> u8);
    println!("generic function deref {}", call_deref(&function, 3));

    let mut function_mut = AssertUnwindSafe(increment as fn(u8) -> u8);
    println!(
        "generic function deref mut {}",
        call_deref_mut(&mut function_mut, 3)
    );
}

fn plus_four(input: u8) -> u8 {
    input + 4
}

fn plus_five(input: u8) -> u8 {
    input + 5
}

fn asserted_callable_consumers() {
    let function_field = AssertUnwindSafe(plus_four as fn(u8) -> u8);
    let read_function: fn(u8) -> u8 = function_field.0;
    println!("field function {}", read_function(1));

    let closure_field = AssertUnwindSafe(|input: u8| input + 6);
    let read_closure: fn(u8) -> u8 = closure_field.0;
    println!("field closure {}", read_closure(1));

    let dereferenced = AssertUnwindSafe(plus_four as fn(u8) -> u8);
    println!(
        "dereferenced {} method {}",
        (*dereferenced)(2),
        dereferenced.deref()(3)
    );

    let mut changed = AssertUnwindSafe(plus_four as fn(u8) -> u8);
    let changed_place = &mut *changed;
    *changed_place = plus_five;
    println!("deref mut {}", changed(1));
    changed.0 = plus_four;
    println!("field assigned {}", changed(1));

    let destructured = AssertUnwindSafe(plus_five as fn(u8) -> u8);
    let AssertUnwindSafe(inner) = destructured;
    println!("destructured {}", inner(1));

    let caught = AssertUnwindSafe(|| 17_u8);
    println!("caught named {:?}", catch_unwind(caught).ok());

    {
        let marker = PrintedDrop(String::from("asserted owning closure"));
        let mut owning = AssertUnwindSafe(move |input: u8| {
            println!("capture {}", marker.0);
            input + 7
        });
        println!("owning deref {}", call_deref(&owning, 1));
        println!("owning deref mut {}", call_deref_mut(&mut owning, 2));
    }
}

pub fn main() {
    caught_write();
    markers();
    wrapper_values();
    wrapped_future();
    wrapped_functions_in_generic_code();
    asserted_callable_consumers();
}
