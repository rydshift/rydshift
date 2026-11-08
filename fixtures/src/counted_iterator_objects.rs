//! Iterator trait objects in an `Rc`, alone and behind a `RefCell`, share their source storage.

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
}
