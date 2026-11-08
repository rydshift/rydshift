//! A user-defined `Try` chooses how `?` branches and how its residual becomes the return value.

use std::convert::Infallible;
use std::ops::{ControlFlow, FromResidual, Try};

struct Outcome<T>(Result<T, u8>);

impl<T> Try for Outcome<T> {
    type Output = T;
    type Residual = Result<Infallible, u8>;

    fn from_output(output: T) -> Self {
        Self(Ok(output))
    }

    fn branch(self) -> ControlFlow<Self::Residual, Self::Output> {
        match self.0 {
            Ok(value) => ControlFlow::Continue(value),
            Err(error) => ControlFlow::Break(Err(error)),
        }
    }
}

impl<T> FromResidual<Result<Infallible, u8>> for Outcome<T> {
    fn from_residual(residual: Result<Infallible, u8>) -> Self {
        match residual {
            Ok(never) => match never {},
            Err(error) => Self(Err(error)),
        }
    }
}

fn add_one(value: Outcome<i32>) -> Outcome<i32> {
    Outcome::from_output(value? + 1)
}

fn show(value: Outcome<i32>) {
    match value.0 {
        Ok(value) => println!("ok {value}"),
        Err(error) => println!("err {error}"),
    }
}

fn increment_flow(value: ControlFlow<u8, u8>) -> ControlFlow<u8, u8> {
    let inner = value?;
    ControlFlow::Continue(inner + 1)
}

fn show_flow(value: ControlFlow<u8, u8>) {
    match value {
        ControlFlow::Continue(value) => println!("continue {value}"),
        ControlFlow::Break(value) => println!("break {value}"),
    }
}

pub fn main() {
    show(add_one(Outcome(Ok(4))));
    show(add_one(Outcome(Err(7))));
    show_flow(increment_flow(ControlFlow::Continue(4)));
    show_flow(increment_flow(ControlFlow::Break(7)));
}
