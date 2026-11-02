//@ backend: swift
// A `#[track_caller]` method of an impl of a dependency's trait none of whose impls there
// tracks: the dependency's calls through a bound hand no location, where Rust hands this impl
// one.

pub struct Plain;

impl named::Named for Plain {
    #[track_caller]
    fn name(&self) -> u8 { //~ ERROR a `#[track_caller]` method of an impl of another crate's trait whose calls through a bound hand no caller location
        1
    }
}

pub fn named_through_bound() -> u8 {
    named::name_of(&Plain)
}
