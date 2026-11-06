//@ backend: typescript
// The TypeScript runtime holds a `TypeId` as rustc's hash written as text, which hashes, orders
// and writes otherwise than Rust's.

use std::any::TypeId;
use std::collections::HashSet;

pub fn hashed() -> usize { //~ ERROR rydshift: the TypeScript back end does not translate a `TypeId`'s hash, order or formatting
    let mut seen = HashSet::new();
    seen.insert(TypeId::of::<u8>());
    seen.len()
}

pub fn ordered() -> bool { //~ ERROR rydshift: the TypeScript back end does not translate a `TypeId`'s hash, order or formatting
    TypeId::of::<u8>() < TypeId::of::<u16>()
}

pub fn written() -> String { //~ ERROR rydshift: the TypeScript back end does not translate a `TypeId`'s hash, order or formatting
    format!("{:?}", TypeId::of::<u8>())
}
