//! A method of a program's trait object that takes `self: Rc<Self>` or `self: Arc<Self>`, which
//! the island calls on the allocation the two sides share, the program's method handed that
//! allocation with its count as the island left it; and an `Rc` the island moves to a method of
//! the program's, which the program counts once; and an object that borrows for a lifetime of its
//! own, shared for no longer.

use std::rc::Rc;
use std::sync::Arc;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

trait Spent {
    fn spend(self: Rc<Self>) -> u32;
    fn named(&self) -> String;
}

/// The program's coin, whose `spend` the island calls on the allocation it shares.
struct Coin {
    worth: u32,
}

impl Spent for Coin {
    fn spend(self: Rc<Self>) -> u32 {
        println!(
            "the program spends coin {} of {} references",
            self.worth,
            Rc::strong_count(&self)
        );
        self.worth
    }

    fn named(&self) -> String {
        format!("coin {}", self.worth)
    }
}

impl Drop for Coin {
    fn drop(&mut self) {
        println!("the program drops its coin {}", self.worth);
    }
}

fn spent(coin: Rc<dyn Spent>) -> u32 {
    set_aside!();
    println!("the island spends {}", coin.named());
    coin.spend()
}

fn spent_held(coin: Rc<dyn Spent>) -> u32 {
    set_aside!();
    let held = Rc::clone(&coin);
    let worth = coin.spend();
    println!(
        "the island still holds {} of {}",
        held.named(),
        Rc::strong_count(&held)
    );
    worth
}

trait Signal: Send + Sync {
    fn fire(self: Arc<Self>) -> usize;
}

/// The program's signal, fired by the island through the allocation it shares.
struct Beacon;

impl Signal for Beacon {
    fn fire(self: Arc<Self>) -> usize {
        Arc::strong_count(&self)
    }
}

fn fired(signal: Arc<dyn Signal>) -> usize {
    set_aside!();
    signal.fire()
}

trait Taker {
    fn take(&self, counted: Rc<u32>) -> usize;
}

/// The program's taker, which counts the references to what the island moves to it.
struct Counting;

impl Taker for Counting {
    fn take(&self, counted: Rc<u32>) -> usize {
        Rc::strong_count(&counted)
    }
}

fn handed<Taking: Taker>(taker: &Taking) -> usize {
    set_aside!();
    let counted = Rc::new(5);
    taker.take(counted)
}

fn handed_kept<Taking: Taker>(taker: &Taking) -> (usize, usize) {
    set_aside!();
    let counted = Rc::new(6);
    let taken = taker.take(Rc::clone(&counted));
    (taken, Rc::strong_count(&counted))
}

trait Reading {
    fn read(&self) -> u32;
}

/// The program's reading of what it borrows, shared with the island for no longer.
struct Borrowing<'value> {
    value: &'value u32,
}

impl Reading for Borrowing<'_> {
    fn read(&self) -> u32 {
        *self.value
    }
}

fn read_twice(reading: Rc<dyn Reading + '_>) -> u32 {
    set_aside!();
    reading.read() * 2
}

pub fn main() {
    let coin: Rc<dyn Spent> = Rc::new(Coin { worth: 7 });
    println!("spent: {}", spent(Rc::clone(&coin)));
    println!("after: {}", Rc::strong_count(&coin));
    println!("spent while held: {}", spent_held(Rc::clone(&coin)));
    println!("spent last: {}", spent(coin));
    let beacon: Arc<dyn Signal> = Arc::new(Beacon);
    println!("fired: {}", fired(Arc::clone(&beacon)));
    println!("fired last: {}", fired(beacon));
    println!("handed: {}", handed(&Counting));
    println!("handed and kept: {:?}", handed_kept(&Counting));
    let value = 21;
    let reading: Rc<dyn Reading + '_> = Rc::new(Borrowing { value: &value });
    println!(
        "read twice: {} {}",
        read_twice(Rc::clone(&reading)),
        Rc::strong_count(&reading)
    );
}
