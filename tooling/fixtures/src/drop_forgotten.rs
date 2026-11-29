//! A value forgotten, taken out, or moved into what is dropped elsewhere is dropped once, where
//! Rust drops it, or never.

use std::mem::{self, ManuallyDrop};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn consume(value: Noisy) {
    println!("consuming {}", value.0);
}

pub fn main() {
    mem::forget(Noisy("forgotten"));
    let manual = ManuallyDrop::new(Noisy("manual"));
    println!("manual holds {}", manual.0);
    let released = ManuallyDrop::into_inner(ManuallyDrop::new(Noisy("released")));
    println!("released {}", released.0);
    let mut counter = ManuallyDrop::new(5_u32);
    *counter += 1;
    let copied = counter;
    *counter += 10;
    println!("counter {} copied {} {:?}", *counter, *copied, counter);
    let mut labels = ManuallyDrop::new(vec![String::from("a")]);
    labels.push(String::from("b"));
    println!("labels {:?} {}", labels, labels.len());
    let mut slot = Some(Noisy("taken"));
    let taken = slot.take();
    println!("slot is now {}", slot.is_none());
    drop(taken);
    let mut kept = Noisy("kept");
    let old = mem::replace(&mut kept, Noisy("replacement"));
    println!("replaced {} with {}", old.0, kept.0);
    consume(old);
    let boxed = Box::new(Noisy("boxed"));
    let unboxed = *boxed;
    println!("unboxed {}", unboxed.0);
    let nested = Box::new(Box::new(Noisy("nested")));
    let inner = **nested;
    println!("inner {}", inner.0);
    println!("end of main");
}
