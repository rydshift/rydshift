//! `Rc<dyn Trait>`s and `Arc<dyn Trait>`s across an island's boundary, one allocation the program
//! and the island share whichever side made its object: the program's objects taken by the
//! island, which calls their methods through the program, and the island's given to the program,
//! which calls theirs through the island; one passed through and given back, one kept by one
//! island function and given back by another, counted on both sides, changed through `get_mut`
//! where one side holds the one reference, upgraded from a weak reference while the other side
//! holds a strong one and not once both let go, and each object dropped once, by the side that made
//! it, as the last reference goes.

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

trait Shape {
    fn area(&self) -> u32;
    fn named(&self) -> String;
}

/// The program's shape.
struct Square {
    side: u32,
}

impl Shape for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }

    fn named(&self) -> String {
        format!("square {}", self.side)
    }
}

impl Drop for Square {
    fn drop(&mut self) {
        println!("the program drops its square {}", self.side);
    }
}

/// The island's shape, which only island functions make, and which only the island drops.
struct Strip {
    length: u32,
}

impl Shape for Strip {
    fn area(&self) -> u32 {
        self.length
    }

    fn named(&self) -> String {
        format!("strip {}", self.length)
    }
}

impl Drop for Strip {
    fn drop(&mut self) {
        println!("the island drops its strip {}", self.length);
    }
}

fn measured(shape: Rc<dyn Shape>) -> u32 {
    set_aside!();
    println!(
        "the island measures {} of {} references",
        shape.named(),
        Rc::strong_count(&shape)
    );
    shape.area()
}

fn strip(length: u32) -> Rc<dyn Shape> {
    set_aside!();
    Rc::new(Strip { length })
}

fn passed(shape: Rc<dyn Shape>) -> Rc<dyn Shape> {
    set_aside!();
    println!("passed through {} references", Rc::strong_count(&shape));
    shape
}

fn larger(first: Rc<dyn Shape>, second: Rc<dyn Shape>) -> Rc<dyn Shape> {
    set_aside!();
    if first.area() >= second.area() {
        first
    } else {
        second
    }
}

thread_local! {
    static KEPT: RefCell<Option<Rc<dyn Shape>>> = const { RefCell::new(None) };
}

fn keep(shape: Rc<dyn Shape>) {
    set_aside!();
    KEPT.with(|kept| *kept.borrow_mut() = Some(shape));
}

fn kept() -> Option<Rc<dyn Shape>> {
    set_aside!();
    KEPT.with(|kept| kept.borrow().clone())
}

fn forget_kept() {
    set_aside!();
    KEPT.with(|kept| *kept.borrow_mut() = None);
}

fn dropped(shape: Rc<dyn Shape>) {
    set_aside!();
    println!("the island lets go of {}", shape.named());
}

trait Counter: Send + Sync {
    fn next(&self) -> u32;
}

/// The program's counter, which the island counts with across calls.
struct Ticks {
    count: Mutex<u32>,
}

impl Counter for Ticks {
    fn next(&self) -> u32 {
        let Ok(mut count) = self.count.lock() else {
            return 0;
        };
        *count += 1;
        *count
    }
}

fn counted_thrice(counter: Arc<dyn Counter>) -> Vec<u32> {
    set_aside!();
    (0..3).map(|_| counter.next()).collect()
}

/// The island's counter, which counts down.
struct Countdown {
    left: Mutex<u32>,
}

impl Counter for Countdown {
    fn next(&self) -> u32 {
        let Ok(mut left) = self.left.lock() else {
            return 0;
        };
        *left = left.saturating_sub(1);
        *left
    }
}

fn countdown(from: u32) -> Arc<dyn Counter> {
    set_aside!();
    Arc::new(Countdown {
        left: Mutex::new(from),
    })
}

pub fn main() {
    let square: Rc<dyn Shape> = Rc::new(Square { side: 3 });
    println!("measured: {}", measured(Rc::clone(&square)));
    println!("after: {}", Rc::strong_count(&square));

    let given = strip(5);
    println!(
        "given: {} of area {}, counted {}",
        given.named(),
        given.area(),
        Rc::strong_count(&given)
    );
    println!("measured given: {}", measured(Rc::clone(&given)));

    let back = passed(Rc::clone(&square));
    println!(
        "same allocation: {} counted {}",
        Rc::ptr_eq(&square, &back),
        Rc::strong_count(&square)
    );
    drop(back);
    let strip_back = passed(Rc::clone(&given));
    println!("same strip: {}", Rc::ptr_eq(&given, &strip_back));
    drop(strip_back);

    let winner = larger(Rc::clone(&square), Rc::clone(&given));
    println!(
        "larger: {} {} {}",
        winner.named(),
        Rc::ptr_eq(&winner, &square),
        Rc::ptr_eq(&winner, &given)
    );
    drop(winner);

    keep(Rc::clone(&square));
    println!("kept by the island: {}", Rc::strong_count(&square));
    if let Some(again) = kept() {
        println!(
            "given back by another function: {} {} counted {}",
            again.named(),
            Rc::ptr_eq(&again, &square),
            Rc::strong_count(&square)
        );
    }
    forget_kept();
    println!("forgotten: {}", Rc::strong_count(&square));

    let mut alone = square;
    println!("get_mut alone: {}", Rc::get_mut(&mut alone).is_some());
    let other = Rc::clone(&alone);
    println!("get_mut shared: {}", Rc::get_mut(&mut alone).is_some());
    drop(other);

    let weak: Weak<dyn Shape> = Rc::downgrade(&alone);
    keep(alone);
    println!(
        "upgraded while the island holds it: {:?}",
        weak.upgrade().map(|shape| shape.named())
    );
    forget_kept();
    println!("upgraded once both let go: {}", weak.upgrade().is_none());

    let island_weak = Rc::downgrade(&given);
    dropped(given);
    println!(
        "the strip once dropped: {}",
        island_weak.upgrade().is_none()
    );

    let ticks: Arc<dyn Counter> = Arc::new(Ticks {
        count: Mutex::new(0),
    });
    println!("counted: {:?}", counted_thrice(Arc::clone(&ticks)));
    println!("counted again: {:?}", counted_thrice(Arc::clone(&ticks)));
    println!("ticks: {} {}", ticks.next(), Arc::strong_count(&ticks));

    let down = countdown(10);
    println!("countdown: {} {}", down.next(), down.next());
    println!("counted down: {:?}", counted_thrice(Arc::clone(&down)));
    println!("down: {}", Arc::strong_count(&down));
}
