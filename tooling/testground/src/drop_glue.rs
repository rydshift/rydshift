//! Covers: fixtures::drop_glue_queries.
//! `mem::needs_drop`, of types the caller knows and of types generic code builds of what it is
//! handed: a type has drop glue where it implements `Drop` or holds a part that has, and an array
//! of none has none whatever it holds.

use std::any::Any;
use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::{ManuallyDrop, needs_drop};
use std::rc::Rc;

struct Loud;

impl Drop for Loud {
    fn drop(&mut self) {
        println!("loud dropped");
    }
}

struct Quiet {
    count: u32,
}

struct Wrapper<T> {
    held: T,
}

enum Either<L, R> {
    Left(L),
    Right(R),
}

fn generic<T>(label: &str) {
    println!(
        "{label}: {} {} {} {} {} {} {} {} {}",
        needs_drop::<T>(),
        needs_drop::<(T, u8)>(),
        needs_drop::<[T; 0]>(),
        needs_drop::<[T; 3]>(),
        needs_drop::<Option<T>>(),
        needs_drop::<Wrapper<T>>(),
        needs_drop::<Either<u8, T>>(),
        needs_drop::<ManuallyDrop<T>>(),
        needs_drop::<Vec<T>>(),
    );
}

/// What a container generic over its items does with it: drops what it truncates only where
/// the items have drop glue.
fn truncated<T: Default>(items: &mut [T], keep: usize) -> usize {
    if !needs_drop::<T>() {
        return 0;
    }
    items
        .iter_mut()
        .skip(keep)
        .map(|item| drop(std::mem::take(item)))
        .count()
}

pub fn main() {
    println!(
        "known: {} {} {} {} {} {} {}",
        needs_drop::<u32>(),
        needs_drop::<String>(),
        needs_drop::<&String>(),
        needs_drop::<Loud>(),
        needs_drop::<Quiet>(),
        needs_drop::<Box<u8>>(),
        needs_drop::<Rc<u8>>(),
    );
    println!(
        "held: {} {} {} {} {}",
        needs_drop::<Cell<u32>>(),
        needs_drop::<PhantomData<String>>(),
        needs_drop::<ManuallyDrop<String>>(),
        needs_drop::<[String; 0]>(),
        needs_drop::<Wrapper<Quiet>>(),
    );
    println!(
        "unsized: {} {} {} {}",
        needs_drop::<str>(),
        needs_drop::<[u8]>(),
        needs_drop::<[String]>(),
        needs_drop::<dyn Any>(),
    );
    generic::<u8>("u8");
    generic::<String>("String");
    generic::<Loud>("Loud");
    generic::<Quiet>("Quiet");
    generic::<(u8, Quiet)>("pair");
    let mut numbers = [1_u32, 2, 3];
    let mut texts = [String::from("a"), String::from("b"), String::from("c")];
    println!(
        "truncated {} {} {:?} {:?}",
        truncated(&mut numbers, 1),
        truncated(&mut texts, 1),
        numbers,
        texts
    );
    let quiet = Quiet { count: 2 };
    let wrapped = Wrapper { held: Loud };
    for either in [
        Either::Left(quiet.count.try_into().unwrap_or(0)),
        Either::Right(wrapped.held),
    ] {
        match either {
            Either::Left(value) => println!("left {value}"),
            Either::Right(loud) => drop(loud),
        }
    }
}
