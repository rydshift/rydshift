#![feature(generic_const_exprs)]
#![expect(incomplete_features, reason = "a constant computed of a type is the case")]
// The constant is computed in the item that declares it, at that item's own type parameter, whose
// layout only that item is handed.

use std::marker::PhantomData;

pub struct Bytes<Held>
where
    [(); size_of::<Held>()]:,
{
    pub bytes: [u8; size_of::<Held>()],
    pub held: PhantomData<Held>,
}

pub fn first<Other>(value: &Bytes<Other>) -> u8
where
    [(); size_of::<Other>()]:,
{
    value.bytes[0] //~ ERROR rydshift: a constant computed of a type parameter, named at another type than its own item's
}
