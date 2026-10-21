// Nightly forms the IR has none for: a const argument that is a borrow, and a guard pattern;
// and standard items it lacks: a range given by its bounds, and `Poll::map`.

#![feature(adt_const_params, unsized_const_params, guard_patterns)]
#![expect(incomplete_features)]

use std::ops::Bound;
use std::task::Poll;

pub fn named<const NAME: &'static str>() -> usize {
    NAME.len()
}

pub fn hello() -> usize {
    named::<"hello">()
    //~^ ERROR rydshift: the const argument `"hello"` is not a scalar, nor a struct, an enum, a tuple or an array of the crate's made of them
}

pub fn positive(value: Option<i32>) -> bool {
    match value {
        Some(number if number > 0) => true,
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
