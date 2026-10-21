// What a trait object cannot be: one of a standard trait the runtime has no vtable for, and an
// iterator held in a wrapper of the runtime's, which would hold the program's iterator unwrapped.

use std::cell::RefCell;
use std::rc::Rc;

pub fn viewed() -> usize {
    let text: Box<dyn AsRef<str>> = Box::new(String::from("text"));
    //~^ ERROR rydshift: standard trait object `dyn AsRef` is not supported
    text.as_ref().as_ref().len()
}

pub fn shared() -> Option<u8> {
    let items: Rc<RefCell<dyn Iterator<Item = u8>>> = Rc::new(RefCell::new(vec![1u8].into_iter()));
    //~^ ERROR rydshift: a `dyn Iterator` held in `
    items.borrow_mut().next()
}
