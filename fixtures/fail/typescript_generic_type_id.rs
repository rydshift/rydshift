//@ backend: typescript
// Generic code is handed the identity of a type built of its parameters, which the TypeScript
// back end does not hand on yet.

use std::any::TypeId;

pub fn vector_identity<T: 'static>() -> TypeId {
    TypeId::of::<Vec<T>>()
    //~^ ERROR rydshift: the TypeScript back end does not translate the identity of a type generic code builds
}
