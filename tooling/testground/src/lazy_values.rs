//! Covers: fixtures::lazy_cells.
//! `OnceCell`, `OnceLock`, `LazyCell` and `LazyLock`: set once, read, taken, made by their closures
//! when first forced, written, cloned and compared, a value handed to a `Deref` bound, and each
//! panic of forcing one whose closure panicked.

use std::cell::{LazyCell, OnceCell};
use std::ops::Deref;
use std::sync::{LazyLock, OnceLock};

static COUNTED: LazyLock<Vec<u32>> = LazyLock::new(|| {
    println!("made the static");
    vec![1, 2, 3]
});

static SET_ONCE: OnceLock<String> = OnceLock::new();

fn length<T: Deref<Target = Vec<u32>>>(held: &T) -> usize {
    held.len()
}

fn once_cells() {
    let cell: OnceCell<u32> = OnceCell::new();
    println!("{cell:?} {:?}", cell.get());
    println!("{:?} {:?}", cell.set(5), cell.set(6));
    println!("{cell:?} {}", cell.get_or_init(|| 7));
    let mut owned = cell.clone();
    println!("{:?} {:?}", owned.take(), owned);
    println!("{:?}", owned.get_mut());
    println!("{}", OnceCell::from(3) == OnceCell::from(3));
    println!("{:?}", OnceCell::from(String::from("held")).into_inner());
    println!("{:?}", SET_ONCE.set(String::from("first")));
    println!(
        "{:?} {:?}",
        SET_ONCE.set(String::from("second")),
        SET_ONCE.get()
    );
    let lock: OnceLock<u8> = OnceLock::new();
    println!("{} {lock:?}", lock.get_or_init(|| 9));
}

fn lazy_cells() {
    let lazy = LazyCell::new(|| {
        println!("made the cell");
        vec![4_u32, 5]
    });
    println!("before");
    println!("{:?} {}", *lazy, lazy.len());
    println!("{}", length(&lazy));
    println!("{lazy:?}");
    let mut changed = LazyCell::new(|| vec![1_u32]);
    changed.push(2);
    println!("{:?}", *changed);
    println!("{:?}", LazyCell::force(&changed));
    println!("before static");
    println!("{:?} {}", *COUNTED, length(&COUNTED));
    println!("{:?}", COUNTED.first());
    let local = LazyLock::new(|| String::from("lock"));
    println!("{} {local:?}", local.len());
}

pub fn main() {
    once_cells();
    lazy_cells();
}

/// A cell whose closure panicked is poisoned, and forcing it again panics.
pub fn panic_case_lazy_cell_poisoned() {
    let lazy: LazyCell<u32> = LazyCell::new(|| panic!("no value"));
    let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| *lazy));
    println!("{}", first.is_err());
    println!("{}", *lazy);
}

/// Setting a `OnceCell` from within its own initializer panics.
pub fn panic_case_once_cell_reentrant_init() {
    let cell: OnceCell<u32> = OnceCell::new();
    let value = cell.get_or_init(|| {
        let _ = cell.set(1);
        2
    });
    println!("{value}");
}
