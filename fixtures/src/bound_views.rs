//! The standard library's `Deref`, `AsRef` and `Borrow` handed to generic code through a bound:
//! a guard, a pin of a box, a `ManuallyDrop` and a `Cow`, and text and slices viewed through boxes,
//! shared pointers and `Cow`s.

use std::borrow::{Borrow, Cow};
use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

fn shown<D: Deref>(value: D) -> String
where
    D::Target: std::fmt::Debug,
{
    format!("{:?}", &*value)
}

fn as_bytes_len<T: AsRef<[u8]> + ?Sized>(value: &T) -> usize {
    value.as_ref().len()
}

fn as_str_len<T: AsRef<str> + ?Sized>(value: &T) -> usize {
    value.as_ref().len()
}

fn upper<T: Borrow<str>>(value: T) -> String {
    value.borrow().to_uppercase()
}

pub fn main() {
    let cell = RefCell::new(5u8);
    println!(
        "{} {} {} {} {}",
        shown(cell.borrow()),
        shown(Box::pin(7u8)),
        shown(std::mem::ManuallyDrop::new(8u8)),
        shown(Cow::Borrowed("cow")),
        shown(Rc::new('r'))
    );
    println!(
        "{} {} {} {}",
        as_bytes_len(&Cow::Borrowed(&[1u8, 2][..])),
        as_bytes_len(&Box::<[u8]>::from([1u8])),
        as_str_len(&Rc::<str>::from("rc")),
        as_str_len(&Cow::<str>::Owned(String::from("owned")))
    );
    println!(
        "{} {} {}",
        upper(Cow::Borrowed("c")),
        upper(Box::<str>::from("b")),
        upper(Rc::<str>::from("r"))
    );
}
