//! Standard impls of what threads share handed through generic bounds: a condition variable's
//! `Default`, a lock guard's `Deref`, and the derives of a channel's send errors over what they
//! hold.

use std::fmt::Debug;
use std::ops::Deref;
use std::sync::{Condvar, Mutex, RwLock, mpsc};

fn read<T: Deref<Target = i32>>(guard: T) -> i32 {
    *guard + 1
}

fn made<T: Default>() -> T {
    T::default()
}

fn cloned<T: Clone>(value: &T) -> T {
    value.clone()
}

fn copied<T: Copy>(value: T) -> T {
    value
}

fn equal<T: PartialEq>(left: &T, right: &T) -> bool {
    left == right
}

fn shown<T: Debug>(value: T) -> String {
    format!("{value:?}")
}

pub fn main() {
    let condvar: Condvar = made();
    println!("condvar {condvar:?}");
    let (sender, receiver) = mpsc::channel::<i32>();
    drop(receiver);
    if let Err(error) = sender.send(3) {
        let again = cloned(&error);
        println!(
            "send error {} {} {}",
            equal(&error, &again),
            shown(copied(again)),
            equal(&copied(error), &error)
        );
    }
    let (bounded, receiver) = mpsc::sync_channel::<u8>(0);
    if let Err(error) = bounded.try_send(1) {
        let again = cloned(&error);
        println!("try send error {} {}", equal(&error, &again), shown(again));
    }
    drop(receiver);
    let lock = Mutex::new(1);
    println!(
        "mutex {}",
        read(lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))
    );
    let shared = RwLock::new(2);
    println!(
        "read {}",
        read(
            shared
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
        )
    );
    println!(
        "write {}",
        read(
            shared
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
        )
    );
}
