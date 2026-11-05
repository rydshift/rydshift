//@ backend: typescript

use std::num::{Saturating, Wrapping};

pub fn wrapped() {
    let _turns = Wrapping(250_u8);
    //~^ ERROR rydshift: the TypeScript back end does not translate `num::Wrapping`
}

pub fn saturated() {
    let _level = Saturating(120_i8);
    //~^ ERROR rydshift: the TypeScript back end does not translate `num::Saturating`
}
