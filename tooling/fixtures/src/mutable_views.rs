//! `Deref`, `AsRef`, `AsMut`, `Borrow` and `BorrowMut` of a `&mut` and of a box, handed to
//! generic code: a mutable slice is the window it views, and a box lends the place it holds.

use std::borrow::{Borrow, BorrowMut};
use std::fmt::Debug;
use std::ops::Deref;

fn derefed<T: Deref<Target = U>, U: ?Sized + Debug>(value: T) {
    println!("{:?}", &*value);
}

fn viewed<T: AsRef<[i32]>>(value: T) {
    println!("{:?}", value.as_ref());
}

fn borrowed<T: Borrow<[i32]>>(value: T) {
    println!("{:?}", value.borrow());
}

fn mutated<T: AsMut<[i32]>>(mut value: T) {
    value.as_mut()[0] = 9;
    println!("{:?}", value.as_mut());
}

fn borrowed_mut<T: BorrowMut<[i32]>>(mut value: T) {
    value.borrow_mut()[0] = 7;
    println!("{:?}", value.borrow_mut());
}

fn reset<T: AsMut<U>, U: Debug + Default>(mut value: T) {
    *value.as_mut() = U::default();
    println!("{:?}", value.as_mut());
}

fn reset_borrowed<T: BorrowMut<U>, U: Debug + Default>(mut value: T) {
    *value.borrow_mut() = U::default();
    println!("{:?}", value.borrow_mut());
}

#[expect(
    clippy::useless_asref,
    reason = "the fixture exercises the selected reflexive AsMut witness"
)]
fn same<T: ?Sized + AsMut<T> + Debug>(value: &mut T) {
    println!("{:?}", value.as_mut());
}

fn viewed_mut<T: AsMut<U>, U: ?Sized + Debug>(mut value: T) {
    println!("{:?}", value.as_mut());
}

fn forwarded<T, U: ?Sized + Debug>(mut value: &mut T)
where
    for<'value> &'value mut T: AsMut<U>,
{
    println!("{:?}", <&mut T as AsMut<U>>::as_mut(&mut value));
}

pub fn main() {
    let mut number = 5;
    derefed::<&mut i32, i32>(&mut number);
    let mut text = String::from("deref");
    derefed::<&mut String, String>(&mut text);
    let mut list = vec![1, 2];
    derefed::<&mut [i32], [i32]>(&mut list[..]);
    viewed(&mut list[..]);
    borrowed(&mut list[..]);
    mutated(&mut list[..]);
    borrowed_mut(&mut list[1..]);
    println!("{list:?}");
    reset::<Box<i32>, i32>(Box::new(4));
    reset_borrowed::<Box<u8>, u8>(Box::new(3));
    let boxed_slice: Box<[i32]> = vec![4, 5].into_boxed_slice();
    mutated(boxed_slice);
    same::<[i32]>(&mut list);
    viewed_mut::<&mut [i32], [i32]>(&mut list);
    reset::<Box<String>, String>(Box::new(String::from("reset")));
    let mut boxed = Box::new(4_i32);
    forwarded::<Box<i32>, i32>(&mut boxed);
    println!("{number} {text}");
}
