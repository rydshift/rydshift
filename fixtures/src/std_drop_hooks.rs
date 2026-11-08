//! A panic hook that owns a value with a destructor drops it as `set_hook` replaces it or as what
//! `take_hook` gives drops, and a thread's own cell drops the value its `set` replaces. A closure
//! that owns a value, handed to `LocalKey::try_with` or `update`, drops as that call ends.

use std::cell::{Cell, RefCell};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

thread_local! {
    static HELD: RefCell<Noisy> = const { RefCell::new(Noisy("thread first")) };
    static COUNT: Cell<u32> = const { Cell::new(1) };
}

fn hooks() {
    let first = Noisy("first hook value");
    std::panic::set_hook(Box::new(move |_| {
        println!("hook holding {}", first.0);
    }));
    println!("first hook set");
    let second = Noisy("second hook value");
    std::panic::set_hook(Box::new(move |_| {
        println!("hook holding {}", second.0);
    }));
    println!("second hook set");
    let taken = std::panic::take_hook();
    println!("hook taken");
    drop(taken);
    println!("hook dropped");
}

fn locals() {
    HELD.set(Noisy("thread second"));
    println!("thread value set");
    HELD.with_borrow(|held| println!("thread holds {}", held.0));
    let owned = Noisy("try_with capture");
    let read = HELD.try_with(move |held| {
        let _ = &owned;
        held.borrow().0
    });
    println!("try_with read {read:?}");
    let replaced = HELD.replace(Noisy("thread third"));
    println!("thread replaced {}", replaced.0);
    let owned = Noisy("update capture");
    COUNT.update(move |count| {
        let _ = &owned;
        count + 1
    });
    println!("update gave {}", COUNT.get());
}

pub fn main() {
    hooks();
    locals();
}
