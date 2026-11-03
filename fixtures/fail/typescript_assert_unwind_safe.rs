//@ backend: typescript

use std::panic::AssertUnwindSafe;

pub fn wrapped() {
    let _value = AssertUnwindSafe(3_u8);
    //~^ ERROR rydshift: the TypeScript back end does not translate `AssertUnwindSafe`
}
