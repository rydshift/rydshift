// Nightly forms the IR has none for: a trait alias, a generic constant, a const argument that
// is a value of a type of the crate, and a deref pattern; and standard items it lacks: a
// range given by its bounds, and `Poll::map`.

#![feature(trait_alias, generic_const_items, adt_const_params, deref_patterns)]
#![expect(incomplete_features)]

use std::fmt::Display;
use std::marker::ConstParamTy;
use std::ops::Bound;
use std::task::Poll;

pub trait Shown = Display;
//~^ ERROR rydshift: a trait alias is not supported

pub const NOTHING<T>: Option<T> = None;
//~^ ERROR rydshift: generic constants are not supported

pub fn nothing() -> Option<u8> {
    NOTHING::<u8>
}

#[derive(PartialEq, Eq, ConstParamTy)]
//~^ ERROR rydshift: trait `std::marker::ConstParamTy_` is not supported
pub enum Mode {
    Fast,
}

pub fn moded<const MODE: Mode>() -> u8 {
    1
}

pub fn fast() -> u8 {
    moded::<{ Mode::Fast }>()
    //~^ ERROR rydshift: the const argument `Mode::Fast` is not a number, a `bool` or a `char`
}

pub fn greeting(text: String) -> bool {
    match text {
        deref!("hello") => true,
        //~^ ERROR rydshift: this pattern is not supported
        _ => false,
    }
}

pub fn bounded(mut values: Vec<u8>) -> Vec<u8> {
    values.drain((Bound::Included(1), Bound::Excluded(2))).collect()
    //~^ ERROR rydshift: the constructor `std::ops::Bound::Included` is not supported
    //~^^ ERROR rydshift: the constructor `std::ops::Bound::Excluded` is not supported
    //~^^^ ERROR rydshift: the type `std::ops::Bound<usize>` is not supported
}

pub fn doubled(poll: Poll<u8>) -> Poll<u16> {
    poll.map(|value| u16::from(value) * 2)
    //~^ ERROR rydshift: `std::task::Poll::<T>::map` is not supported
}
