//! Covers: fixtures::unwind_callables.
//! A callable that is also a pointer: a box or a borrow of a closure, bound by `Deref` and by a
//! function trait that takes a `&mut` of a type parameter, dereferenced and called by generic
//! code; and an `AssertUnwindSafe` of a closure, called once as the closure it holds, by generic
//! code, under `catch_unwind` and through `Deref`.

use std::ops::{Deref, DerefMut};
use std::panic::{self, AssertUnwindSafe};

fn lent<Item, Call>(mut call: Call, item: &mut Item) -> u32
where
    Call: DerefMut<Target: Sized> + FnMut(&mut Item) -> u32,
{
    let _ = &*call;
    let _ = &mut *call;
    call(item) + call(item)
}

/// Calls what the pointer points to, and the pointer.
fn through<Item, Call>(call: Call, item: &mut Item) -> u32
where
    Call: Deref<Target: Fn(&mut Item) -> u32> + Fn(&mut Item) -> u32,
{
    (*call)(item) + call(item)
}

fn once<Output>(call: impl FnOnce() -> Output) -> Output {
    call()
}

fn pointed<Output, Call>(call: Call) -> Output
where
    Call: Deref<Target: Fn() -> Output> + FnOnce() -> Output,
{
    let first = (*call)();
    drop(first);
    call()
}

fn caught<Output>(call: impl FnOnce() -> Output + panic::UnwindSafe) -> Option<Output> {
    panic::catch_unwind(call).ok()
}

pub fn main() {
    let mut total = 0;
    let mut words = vec!["a".to_owned()];
    let pushed = lent(
        Box::new(|words: &mut Vec<String>| {
            total += 1;
            words.push("b".repeat(total));
            u32::try_from(words.len()).unwrap_or(0)
        }),
        &mut words,
    );
    println!("{pushed} {total} {words:?}");
    let mut number = 3_u8;
    let mut grown = |number: &mut u8| {
        *number += 1;
        u32::from(*number)
    };
    println!("{}", lent(&mut grown, &mut number));
    let doubled = |number: &mut u8| {
        *number *= 2;
        u32::from(*number)
    };
    println!("{}", through(&doubled, &mut number));
    println!("{}", through(Box::new(doubled), &mut number));
    println!("{number}");
    println!("{}", once(AssertUnwindSafe(|| number + 1)));
    println!("{}", pointed(AssertUnwindSafe(|| format!("<{number}>"))));
    let mut steps = 0;
    println!(
        "{:?}",
        caught(AssertUnwindSafe(|| {
            steps += 1;
            assert!(steps > 1, "step {steps}");
            steps
        }))
    );
    println!("{steps}");
}
