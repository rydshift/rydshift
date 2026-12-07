//! Covers: fixtures_islands::island_handles, fixtures_islands::island_methods.
//! Values that stay in the island, and methods that run there. A type holding a raw pointer, or
//! a union, has no form in the generated code: translated code holds each by a handle, whatever
//! reads or builds its fields runs in the island, whatever only moves, copies, lends or keeps it
//! is translated, and the island drops it when translated code lets go, a destructor that panics
//! included; a formatter is lent to the island with its options. Such a value may borrow another
//! the island keeps, and the program may lend one for the rest of its run. Methods of a type's
//! own impl and of a trait's, with a receiver and without, in the type's module or another, are
//! island functions beside translated methods of the same impl, reached directly, generically
//! and through `dyn`.

mod handles;
mod methods;

pub fn main() {
    handles::handles();
    methods::methods();
}

pub fn panic_case_a_destructor_that_panics_in_the_island() {
    handles::a_destructor_that_panics();
}

pub fn panic_case_overflow_in_a_method() {
    methods::overflow();
}
