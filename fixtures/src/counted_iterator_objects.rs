//! Iterator trait objects in an `Rc` or boxed cell share their source storage.

use std::cell::RefCell;
use std::rc::Rc;

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        (self.0 > 0).then(|| {
            self.0 -= 1;
            self.0 + 1
        })
    }
}

pub fn main() {
    let range: Rc<dyn Iterator<Item = u32>> = Rc::new(0_u32..3);
    let range_copy = Rc::clone(&range);
    println!("range {} {:?}", Rc::strong_count(&range), range.size_hint());
    drop(range_copy);
    println!("range left {}", Rc::strong_count(&range));

    let custom: Rc<dyn Iterator<Item = u32>> = Rc::new(Countdown(2));
    println!("custom {:?}", custom.size_hint());

    let concrete = Rc::new(RefCell::new(Countdown(3)));
    let cell: Rc<RefCell<dyn Iterator<Item = u32>>> = concrete.clone();
    println!("cell owners {}", Rc::strong_count(&cell));
    println!("cell next {:?}", cell.borrow_mut().next());
    println!("concrete next {:?}", concrete.borrow_mut().next());

    let boxed_concrete = Box::new(RefCell::new(Countdown(2)));
    let boxed: Box<RefCell<dyn Iterator<Item = u32>>> = boxed_concrete;
    println!("boxed next {:?}", boxed.borrow_mut().next());
    println!("boxed next {:?}", boxed.borrow_mut().next());

    let ended: Box<RefCell<dyn DoubleEndedIterator<Item = u32>>> = Box::new(RefCell::new(0_u32..4));
    println!("boxed back {:?}", ended.borrow_mut().next_back());
    println!("boxed front {:?}", ended.borrow_mut().next());

    let exact: Box<RefCell<dyn ExactSizeIterator<Item = u32>>> = Box::new(RefCell::new(2_u32..7));
    println!("boxed len {}", exact.borrow().len());
}
