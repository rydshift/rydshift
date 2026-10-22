// Nightly forms the IR has none for: a const argument that is a borrow, a guard pattern, and `?`
// in what gives a type of the crate's own `FromResidual`; and a standard item it lacks: a range
// given by its bounds.

#![feature(adt_const_params, unsized_const_params, guard_patterns, try_trait_v2)]
#![expect(incomplete_features)]

use std::convert::Infallible;
use std::ops::{Bound, FromResidual};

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

pub struct Outcome(pub u8);

impl FromResidual<Result<Infallible, u8>> for Outcome {
//~^ ERROR rydshift: trait `std::ops::FromResidual` is not supported
    fn from_residual(residual: Result<Infallible, u8>) -> Outcome {
        let Err(code) = residual;
        Outcome(code)
    }
}

pub fn outcome(value: Result<u8, u8>) -> Outcome {
    let inner = value?;
    //~^ ERROR rydshift: `?` in what returns `Outcome` is not supported
    Outcome(inner)
}
