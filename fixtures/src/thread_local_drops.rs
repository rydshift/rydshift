//! `thread_local!` values with destructors on a program's one thread: dropped once the entry
//! ends, the last made first, whether it returned or panicked. A key whose value is being
//! dropped, or was, gives no value to `try_with`, and a destructor may make a key not made yet,
//! which is dropped then too.

use std::cell::{Cell, RefCell};

/// Says when it is dropped, and whether `SECOND` still gives a value then.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        let second = SECOND.try_with(|second| second.borrow().0).is_ok();
        println!("drop {} (second alive: {second})", self.0);
    }
}

struct Capture(&'static str);

impl Drop for Capture {
    fn drop(&mut self) {
        println!("drop closure {}", self.0);
    }
}

/// Made by the drop of `FIRST`'s value, once the thread is destroying its values.
struct Late;

impl Drop for Late {
    fn drop(&mut self) {
        println!("drop late");
    }
}

/// Makes `LATE` as it is dropped.
struct Maker;

impl Drop for Maker {
    fn drop(&mut self) {
        println!("drop maker");
        LATE.with(|_| println!("  late made while dropping"));
    }
}

thread_local! {
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static FIRST: RefCell<Noisy> = RefCell::new(Noisy("first"));
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static SECOND: RefCell<Noisy> = RefCell::new(Noisy("second"));
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static MAKER: Maker = Maker;
    static LATE: Late = const { Late };
    static COUNT: Cell<u32> = const { Cell::new(0) };
}

pub fn main() {
    MAKER.with(|_| println!("made maker"));
    FIRST.with(|first| println!("made {}", first.borrow().0));
    SECOND.with(|second| println!("made {}", second.borrow().0));
    let capture = Capture("update");
    COUNT.update(move |count| {
        let _ = &capture;
        count.saturating_add(1)
    });
    let capture = Capture("with_borrow");
    FIRST.with_borrow(move |first| {
        let _ = &capture;
        println!("borrowed {}", first.0);
    });
    let capture = Capture("with_borrow_mut");
    FIRST.with_borrow_mut(move |first| {
        let _ = &capture;
        first.0 = "changed";
    });
    println!("main ends with count {}", COUNT.get());
}

pub fn panic_case_dropped_after_a_panic() {
    SECOND.with(|second| println!("made {}", second.borrow().0));
    FIRST.with(|first| println!("made {}", first.borrow().0));
    panic!("the entry panics");
}

pub fn panic_case_update_drops_closure() {
    let capture = Capture("update panic");
    COUNT.update(move |_count| {
        let _ = &capture;
        panic!("update closure panics");
    });
}

pub fn panic_case_with_borrow_drops_closure() {
    let capture = Capture("with_borrow panic");
    FIRST.with_borrow(move |_first| {
        let _ = &capture;
        panic!("with_borrow closure panics");
    });
}

pub fn panic_case_with_borrow_mut_drops_closure() {
    let capture = Capture("with_borrow_mut panic");
    FIRST.with_borrow_mut(move |_first| {
        let _ = &capture;
        panic!("with_borrow_mut closure panics");
    });
}
