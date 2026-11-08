//! Covers: fixtures::thread_local_drops.
//! `thread_local!` values with destructors on a program's one thread: dropped once the entry
//! ends, the last made first, whether it returned or panicked. A key whose value is being
//! dropped, or was, gives no value to `try_with`; a destructor may make a key not made yet,
//! which is dropped then too; a closure handed to `update` or `with_borrow` drops as it ends.

use std::cell::{Cell, RefCell};

use crate::kit::owning;

/// Says when it is dropped, and whether `SECOND` still gives a value then.
struct Watcher(&'static str);

impl Drop for Watcher {
    fn drop(&mut self) {
        let second = SECOND.try_with(|second| second.borrow().0).is_ok();
        println!("drop {} (second alive: {second})", self.0);
    }
}

/// Made by the drop of `MAKER`'s value, once the thread is destroying its values.
struct Late;

impl Drop for Late {
    fn drop(&mut self) {
        println!("drop late");
    }
}

struct Maker;

impl Drop for Maker {
    fn drop(&mut self) {
        println!("drop maker");
        LATE.with(|_| println!("  late made while dropping"));
    }
}

thread_local! {
    #[expect(clippy::missing_const_for_thread_local, reason = "a value made the first time the thread reads it")]
    static FIRST: RefCell<Watcher> = RefCell::new(Watcher("first"));
    #[expect(clippy::missing_const_for_thread_local, reason = "a value made the first time the thread reads it")]
    static SECOND: RefCell<Watcher> = RefCell::new(Watcher("second"));
    #[expect(clippy::missing_const_for_thread_local, reason = "a value made the first time the thread reads it")]
    static MAKER: Maker = Maker;
    static LATE: Late = const { Late };
    static COUNT: Cell<u32> = const { Cell::new(0) };
}

pub fn main() {
    MAKER.with(|_| println!("made maker"));
    FIRST.with(|first| println!("made {}", first.borrow().0));
    SECOND.with(|second| println!("made {}", second.borrow().0));
    COUNT.update(owning!("update closure", |count| count.saturating_add(1)));
    FIRST.with_borrow(owning!("with_borrow closure", |first| println!(
        "borrowed {}",
        first.0
    )));
    FIRST.with_borrow_mut(owning!("with_borrow_mut closure", |first| first.0 = "changed"));
    println!("main ends with count {}", COUNT.get());
}

pub fn panic_case_dropped_after_a_panic() {
    SECOND.with(|second| println!("made {}", second.borrow().0));
    FIRST.with(|first| println!("made {}", first.borrow().0));
    panic!("the entry panics");
}

pub fn panic_case_update_closure() {
    COUNT.update(owning!("update panic closure", |_count| panic!(
        "update closure panics"
    )));
}

pub fn panic_case_with_borrow_closure() {
    FIRST.with_borrow(owning!("with_borrow panic closure", |_first| panic!(
        "with_borrow closure panics"
    )));
}

pub fn panic_case_with_borrow_mut_closure() {
    FIRST.with_borrow_mut(owning!("with_borrow_mut panic closure", |_first| panic!(
        "with_borrow_mut closure panics"
    )));
}
