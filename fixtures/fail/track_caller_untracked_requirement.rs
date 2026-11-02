//@ backend: swift
// A `#[track_caller]` method of an impl of a standard trait whose method tracks no caller: the
// runtime's requirement takes no location to hand it.

pub struct Meters(u32);

impl From<u32> for Meters {
    #[track_caller]
    fn from(value: u32) -> Self { //~ ERROR a `#[track_caller]` method of an impl of a standard trait whose method tracks no caller
        Meters(value)
    }
}

pub fn main() {
    let meters: Meters = 3.into();
    println!("{}", meters.0);
}
