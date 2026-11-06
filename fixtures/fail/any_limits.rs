// What a `TypeId` cannot be here: the identity of a type parameter that no `Any` bound names,
// whose type generic code does not know.

use std::any::TypeId;

pub fn unbounded<T: 'static>() -> TypeId {
    TypeId::of::<T>()
    //~^ ERROR rydshift: the `TypeId` of a type parameter with no `Any` bound, or of a closure, is not supported
}
