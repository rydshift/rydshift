//@ backend: swift
// A Swift protocol declares no associated type generic over parameters of its own, so generic
// code has no type for a value of one it reaches through a type parameter. Its layout is handed
// by the caller, and an impl names it at its own type, both of which are translated.

pub trait Combined {
    type Output<U>;

    fn combined<U>(&self) -> usize;
}

pub struct Holder<T>(pub T);

impl<T> Combined for Holder<T> {
    type Output<U> = (T, U);

    fn combined<U>(&self) -> usize {
        std::mem::size_of::<Self::Output<U>>()
    }
}

pub fn layout_through_a_parameter<C: Combined>() -> usize {
    std::mem::size_of::<C::Output<u8>>()
}

pub fn value_through_a_parameter<C: Combined>(value: C::Output<u8>) -> C::Output<u8> {
    //~^ ERROR rydshift: an associated type generic over parameters of its own, reached through a type parameter, which a Swift protocol cannot declare
    value
}
