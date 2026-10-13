use std::cell::Cell;
use std::rc::Rc;

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Bus {
    listeners: Vec<Box<dyn Fn(i32)>>,
}

impl Bus {
    fn subscribe(&mut self, listener: impl Fn(i32) + 'static) {
        self.listeners.push(Box::new(listener));
    }
    fn emit(&self, value: i32) {
        for listener in &self.listeners {
            listener(value);
        }
    }
}

pub fn main() {
    let total = Rc::new(Cell::new(0));
    let mut bus = Bus {
        listeners: Vec::new(),
    };
    let listener_total = Rc::clone(&total);
    bus.subscribe(move |value| listener_total.set(listener_total.get() + value));
    let tag = Noisy("tag");
    bus.subscribe(move |value| println!("{} saw {}", tag.0, value));
    println!("count {}", Rc::strong_count(&total));
    bus.emit(3);
    bus.emit(4);
    println!("total {}", total.get());
    drop(bus);
    println!("count {}", Rc::strong_count(&total));

    let first = Noisy("first");
    let second = Noisy("second");
    let holder = move || println!("holding {}", first.0);
    holder();
    println!("before scope end");
    let borrowed = || println!("borrowing {}", second.0);
    borrowed();

    let once = Noisy("once");
    let consume = move || {
        let taken = once;
        println!("took {}", taken.0);
    };
    consume();

    let kept = Noisy("kept");
    let moved = Noisy("moved");
    let finish = move || {
        let _borrow = &kept;
        drop(moved);
        println!("finishing");
    };
    println!("before finish");
    finish();
    println!("after finish");

    let boxed: Box<dyn FnOnce() -> i32> = {
        let held = Noisy("held");
        Box::new(move || {
            let _borrow = &held;
            5
        })
    };
    println!("boxed {}", boxed());
    println!("end");
}
