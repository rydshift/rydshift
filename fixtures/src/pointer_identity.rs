//! Shared pointers say whether they point at the same value, whatever the value is.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub fn main() {
    let first = Rc::new(5);
    let shared = Rc::clone(&first);
    let equal = Rc::new(5);
    println!(
        "{} {} {}",
        Rc::ptr_eq(&first, &shared),
        Rc::ptr_eq(&first, &equal),
        first == equal
    );
    let cell = Rc::new(RefCell::new(vec![1]));
    let other = cell.clone();
    other.borrow_mut().push(2);
    println!(
        "{:?} {} {}",
        cell.borrow(),
        Rc::ptr_eq(&cell, &other),
        Rc::strong_count(&cell)
    );
    let atomic = Arc::new("text".to_string());
    let copy = Arc::clone(&atomic);
    println!(
        "{} {}",
        Arc::ptr_eq(&atomic, &copy),
        Arc::ptr_eq(&atomic, &Arc::new("text".to_string()))
    );
    drop(copy);
    println!("{}", Arc::strong_count(&atomic));
}
