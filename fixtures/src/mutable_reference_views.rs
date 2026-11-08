//! The standard library's mutable views of a `&mut`: `AsMut` of one is its referent's `AsMut`,
//! and `BorrowMut` of one is the reference it holds.

use std::borrow::BorrowMut;

pub fn main() {
    let mut values = vec![1, 2, 3];
    let mut lent = &mut values;
    let slice: &mut [i32] = AsMut::<[i32]>::as_mut(&mut lent);
    slice[0] = 9;
    println!("{values:?}");
    let mut number = 5;
    let mut held = &mut number;
    let borrowed: &mut i32 = BorrowMut::<i32>::borrow_mut(&mut held);
    *borrowed += 1;
    println!("{number}");
    let mut text = String::from("ab");
    let mut lent_text = &mut text;
    let view: &mut str = <&mut String as AsMut<str>>::as_mut(&mut lent_text);
    println!("{view} {}", view.len());
    println!("{text}");
}
