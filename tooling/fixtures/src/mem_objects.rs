//! `std::mem` of the standard library's shared values and locks, assignment through a `&mut` of
//! one, and one handed to generic code that writes through it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, RwLock};

fn swapped<T>(left: &mut T, right: &mut T) {
    std::mem::swap(left, right);
}

fn overwritten<T>(place: &mut T, value: T) -> T {
    std::mem::replace(place, value)
}

pub fn main() {
    let mut first = Rc::new(String::from("first"));
    let mut second = Rc::new(String::from("second"));
    let kept = Rc::clone(&first);
    std::mem::swap(&mut first, &mut second);
    println!("{first} {second} {}", Rc::strong_count(&kept));
    swapped(&mut first, &mut second);
    println!("{first} {second}");
    let old = overwritten(&mut first, Rc::new(String::from("third")));
    println!("{old} {first} {}", Rc::strong_count(&old));
    drop(old);
    println!("{}", Rc::strong_count(&kept));
    {
        let place = &mut second;
        *place = Rc::new(String::from("assigned"));
    }
    println!("{second}");
    let mut cell = Cell::new(1);
    let previous = std::mem::replace(&mut cell, Cell::new(5));
    println!("{} {}", previous.get(), cell.get());
    let mut other = Cell::new(9);
    std::mem::swap(&mut cell, &mut other);
    println!("{} {}", cell.get(), other.get());
    let mut shared = RefCell::new(vec![1, 2]);
    let taken = std::mem::take(&mut shared);
    println!("{:?} {:?}", taken.borrow(), shared.borrow());
    let mut lock = Mutex::new(3);
    let unlocked = std::mem::replace(&mut lock, Mutex::new(4));
    println!(
        "{:?} {:?}",
        unlocked.lock().map(|guard| *guard),
        lock.lock().map(|guard| *guard)
    );
    let mut read_write = RwLock::new(String::from("read"));
    let mut written = RwLock::new(String::from("write"));
    swapped(&mut read_write, &mut written);
    println!(
        "{:?} {:?}",
        read_write.read().map(|guard| guard.clone()),
        written.read().map(|guard| guard.clone())
    );
    let mut count = AtomicU32::new(7);
    let counted = std::mem::replace(&mut count, AtomicU32::new(8));
    println!(
        "{} {}",
        counted.load(Ordering::Relaxed),
        count.load(Ordering::Relaxed)
    );
    let mut atomic_shared = Arc::new(AtomicU32::new(1));
    let mut atomic_other = Arc::new(AtomicU32::new(2));
    std::mem::swap(&mut atomic_shared, &mut atomic_other);
    println!(
        "{} {}",
        atomic_shared.load(Ordering::Relaxed),
        atomic_other.load(Ordering::Relaxed)
    );
}
