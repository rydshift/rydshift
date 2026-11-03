//@ backend: typescript

use std::num::NonZero;

pub fn parsed() {
    let _parsed = NonZero::<u8>::from_str_radix("A", 16);
    //~^ ERROR rydshift: the TypeScript back end does not translate `NonZero::from_str_radix`
}
