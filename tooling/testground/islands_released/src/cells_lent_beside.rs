//! Covers: fixtures_islands_released::island_cells_beside.
//! A cell in an allocation one crate's island keeps, lent to another crate's island function while
//! it is there: both islands are in one memory, so the second changes the cell where the first
//! keeps it, and the program and the first island read what it left. The allocation itself crosses
//! to the second island too, lent, moved and given back, counted once.

use std::cell::RefCell;
use std::rc::Rc;

use fixtures_islands_counted_dependency::{bumped, counted_beside, doubled, upgraded};

thread_local! {
    static KEPT: RefCell<Option<Rc<RefCell<u32>>>> = const { RefCell::new(None) };
}

/// Keeps the allocation in this crate's island.
fn keep(shared: Rc<RefCell<u32>>) {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    KEPT.with(|kept| *kept.borrow_mut() = Some(shared));
}

/// What the cell this crate's island keeps holds.
fn kept_value() -> Option<u32> {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    KEPT.with(|kept| kept.borrow().as_ref().map(|shared| *shared.borrow()))
}

/// Lets go of the allocation this crate's island keeps.
fn release() {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    KEPT.with(|kept| *kept.borrow_mut() = None);
}

pub fn main() {
    let shared = Rc::new(RefCell::new(40_u32));
    keep(Rc::clone(&shared));
    println!("bumped beside: {}", bumped(&shared));
    println!("bumped again: {}", bumped(&shared));
    println!("the program reads: {}", shared.borrow());
    println!("the keeping island reads: {:?}", kept_value());
    *shared.borrow_mut() += 10;
    println!("bumped after the program: {}", bumped(&shared));
    release();
    println!("bumped once home: {}", bumped(&shared));
    println!("counted: {}", Rc::strong_count(&shared));
    allocations_beside();
}

/// The allocation one crate's island keeps, crossing to the other's.
fn allocations_beside() {
    let shared = Rc::new(RefCell::new(7_u32));
    keep(Rc::clone(&shared));
    println!("counted beside: {:?}", counted_beside(&shared));
    let (first, second) = doubled(Rc::clone(&shared));
    println!(
        "given back the same: {} {}, counted {}",
        Rc::ptr_eq(&first, &shared),
        Rc::ptr_eq(&second, &shared),
        Rc::strong_count(&shared)
    );
    *first.borrow_mut() += 1;
    drop(first);
    drop(second);
    println!("counted once dropped: {}", Rc::strong_count(&shared));
    let weak = Rc::downgrade(&shared);
    println!("upgraded beside: {:?}", upgraded(&weak));
    println!("the keeping island reads: {:?}", kept_value());
    release();
    println!(
        "counted once released: {} {}",
        Rc::strong_count(&shared),
        Rc::weak_count(&shared)
    );
}
