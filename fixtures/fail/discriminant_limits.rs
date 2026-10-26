//@ backend: typescript
// `mem::discriminant` reads the variant of an enum of the program's: generic code cannot name
// the enum, and a standard type's variants are the runtime's.

use std::mem::{self, Discriminant};

pub fn of_parameter<T>(value: &T) -> Discriminant<T> {
    mem::discriminant(value)
    //~^ ERROR rydshift: `mem::discriminant` reads the variant of an enum of the program's, and this value is of none
}

pub fn of_option(value: &Option<u8>) -> Discriminant<Option<u8>> {
    mem::discriminant(value)
    //~^ ERROR rydshift: `mem::discriminant` reads the variant of an enum of the program's, and this value is of none
}
