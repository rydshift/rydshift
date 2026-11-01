//! `thread_local!`: each key's value made by its initializer the first time it is read, and what
//! each method of a key of a `Cell` or of a `RefCell` does to it.

use std::cell::{Cell, RefCell};

thread_local! {
    static COUNTER: Cell<u32> = {
        println!("COUNTER is made");
        Cell::new(1)
    };
    static PRESET: Cell<u32> = {
        println!("PRESET is made");
        Cell::new(100)
    };
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static NAMES: RefCell<Vec<u32>> = {
        println!("NAMES is made");
        RefCell::new(vec![1, 2])
    };
    static TOTAL: RefCell<u64> = const { RefCell::new(10) };
}

thread_local! {
    static GUARDED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

pub fn main() {
    println!("before any read");
    println!("get {}", COUNTER.get());
    println!("get again {}", COUNTER.get());
    COUNTER.set(5);
    println!("after set {}", COUNTER.get());
    println!("replace gave {}", COUNTER.replace(7));
    COUNTER.update(|value| value * 3);
    println!("after update {}", COUNTER.get());
    println!("take gave {}", COUNTER.take());
    println!("after take {}", COUNTER.get());
    let tried: Result<u32, std::thread::AccessError> =
        COUNTER.try_with(|counter| counter.get() + 1);
    println!("try_with gave {tried:?}");
    let doubled = COUNTER.with(|counter| {
        counter.set(counter.get() + 4);
        counter.get() * 2
    });
    println!("with gave {doubled}");

    // A key set before it is read is made of the value set, and its initializer never runs.
    PRESET.set(3);
    println!("preset {}", PRESET.get());

    let nested = COUNTER.with(|counter| {
        DEPTH.with(|depth| {
            depth.set(depth.get() + 1);
            counter.get() + depth.get()
        })
    });
    println!("nested {nested} depth {}", DEPTH.get());

    NAMES.with_borrow_mut(|names| names.push(3));
    println!("names {}", NAMES.with_borrow(|names| names.len()));
    println!(
        "names through with {}",
        NAMES.with(|names| names.borrow().len())
    );
    println!("names replaced {:?}", NAMES.replace(vec![9]));
    println!("names taken {:?}", NAMES.take());
    NAMES.set(vec![4, 5]);
    NAMES.with_borrow(|names| println!("names set {names:?}"));

    TOTAL.with_borrow_mut(|total| *total += 5);
    println!("total {}", TOTAL.with_borrow(|total| *total));
    TOTAL.set(1);
    println!("total replaced {}", TOTAL.replace(2));
    println!(
        "total taken {} then {}",
        TOTAL.take(),
        TOTAL.with_borrow(|total| *total)
    );
}

pub fn panic_case_with_borrow_mut_while_borrowed() {
    GUARDED.with_borrow(|_held| {
        GUARDED.with_borrow_mut(|held| held.push(1));
    });
}
