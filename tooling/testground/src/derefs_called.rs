//! `deref` and `deref_mut` called by name, and through a bound, on every pointer of the standard
//! library that has them: a reference, a box, a pin of each, a counted pointer, a guard, a
//! `Cow`, a string, a vector and the wrappers that hold what they dereference to.

use std::borrow::Cow;
use std::cell::{LazyCell, RefCell};
use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::rc::Rc;

#[derive(Debug)]
struct Named {
    name: String,
    count: u32,
}

fn named(name: &str) -> Named {
    Named {
        name: name.to_owned(),
        count: 1,
    }
}

fn read<Pointer: Deref<Target = u32>>(pointer: &Pointer) -> u32 {
    *pointer.deref()
}

fn raised<Pointer: DerefMut<Target = u32>>(mut pointer: Pointer) -> u32 {
    *pointer.deref_mut() += 1;
    *pointer.deref()
}

fn shared() {
    let value = 1u32;
    println!("reference {}", Deref::deref(&&value));
    println!(
        "boxed {} {}",
        Box::new(2u32).deref(),
        Box::new(named("box")).deref().name
    );
    println!("pinned box {}", Box::pin(3u32).deref());
    println!("pinned {}", Pin::new(&value).deref());
    println!(
        "counted {} {}",
        Rc::new(4u32).deref(),
        Rc::new(named("rc")).deref().count
    );
    println!("string {}", String::from("text").deref().len());
    println!("vector {:?}", vec![5u32, 6].deref().first());
    println!("cow {}", Cow::Borrowed("cow").deref());
    println!("kept {}", ManuallyDrop::new(7u32).deref());
    println!("asserted {}", AssertUnwindSafe(8u32).deref());
    println!("lazy {}", LazyCell::new(|| 9u32).deref());
    println!("guard {}", RefCell::new(10u32).borrow().deref());
    let function: Box<dyn Fn(u32) -> u32> = Box::new(|given| given + 1);
    println!("function {}", function.deref()(10));
}

fn changed() {
    let mut boxed = Box::new(1u32);
    *boxed.deref_mut() += 1;
    let mut object = Box::new(named("changed"));
    object.deref_mut().count += 1;
    println!("{boxed} {object:?}");
    let mut pinned = Box::pin(2u32);
    *pinned.deref_mut() += 1;
    let mut value = 3u32;
    *Pin::new(&mut value).deref_mut() += 1;
    println!("{pinned} {value}");
    let cell = RefCell::new(4u32);
    *cell.borrow_mut().deref_mut() += 1;
    let mut kept = ManuallyDrop::new(5u32);
    *kept.deref_mut() += 1;
    println!("{} {}", cell.borrow(), kept.deref());
}

fn bounded() {
    let mut value = 1u32;
    println!(
        "read {} {} {} {} {}",
        read(&&value),
        read(&Box::new(2)),
        read(&Box::pin(3)),
        read(&Pin::new(&value)),
        read(&Rc::new(4))
    );
    println!(
        "raised {} {} {} {}",
        raised(&mut value),
        raised(Box::new(5)),
        raised(Box::pin(6)),
        raised(Pin::new(&mut value))
    );
    println!("{value}");
}

pub fn main() {
    shared();
    changed();
    bounded();
}
