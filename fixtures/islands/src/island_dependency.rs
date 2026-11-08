//! Island functions of a dependency, reached from this crate's translated code and from one of
//! its own island functions: they run in this crate's island, with one copy of the dependency's
//! statics.

use fixtures_islands_dependency::{Parcel, checksum, label, tally, update};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// Tallies in the island, through the dependency's own function there.
fn tally_inside(value: u32) -> u32 {
    set_aside!();
    tally(value)
}

pub fn main() {
    println!("{}", checksum(b"hello"));
    println!("{}", label(tally(2)));
    println!("{}", label(tally_inside(3)));
    println!("{}", label(tally(4)));
    let parcel = update(Parcel {
        count: 4,
        label: String::from("parcel"),
    });
    println!("{} {}", parcel.count, parcel.label);
}
