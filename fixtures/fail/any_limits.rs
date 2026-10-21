// What a `TypeId` cannot be here: the identity of a type parameter that no `Any` bound names,
// whose type generic code does not know, and a value hashed, ordered or written, which Rust does
// by a hash of the type the translation does not have.

use std::any::TypeId;
use std::collections::HashSet;

pub fn unbounded<T: 'static>() -> TypeId {
    TypeId::of::<T>()
    //~^ ERROR rydshift: the `TypeId` of a type parameter with no `Any` bound, or of a closure, is not supported
}

pub fn hashed() -> usize {
    let mut seen = HashSet::new();
    //~^ ERROR rydshift: a `TypeId` is compared for equality alone: its hash, its order and its formatting are not supported
    seen.insert(TypeId::of::<u8>());
    seen.len()
}
