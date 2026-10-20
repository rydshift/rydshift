// `Rc`'s `==` compares by identity first when what it holds is `Eq`, which Rust decides for each
// type a generic function is called with. Generic code is not told.

use std::rc::Rc;

pub fn same<T: PartialEq>(left: &Rc<T>, right: &Rc<T>) -> bool {
    left == right
    //~^ ERROR rydshift: `==` of an `Rc<T>` compares by identity first when `T` is `Eq`, which generic code is not told
}
