//! A destructor is handed the layout its generic sort reads, captured when its value is built.

use std::fmt::Debug;

struct Sorted<T: Debug + Ord>(Vec<T>);

impl<T: Debug + Ord> Drop for Sorted<T> {
    fn drop(&mut self) {
        self.0.sort();
        println!("{:?}", self.0);
    }
}

pub fn main() {
    let _sorted = Sorted(vec![3_u8, 1, 2]);
}
