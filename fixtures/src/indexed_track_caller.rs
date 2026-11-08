//! A tracked method called on an indexed place receives its source location.

use std::cell::RefCell;

pub fn main() {
    let cells = [RefCell::new(1), RefCell::new(2)];
    *cells[1].borrow_mut() += 3;
    println!("{}", cells[1].borrow());
}

pub fn panic_case_indexed_borrow_mut() {
    let cells = [RefCell::new(1), RefCell::new(2)];
    let _first = cells[1].borrow_mut();
    let _second = cells[1].borrow_mut();
}
