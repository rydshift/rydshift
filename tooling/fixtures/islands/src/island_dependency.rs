//! Island functions of a dependency, reached from this crate's translated code and from one of
//! its own island functions: they run in this crate's island, with one copy of the dependency's
//! statics. Its generic ones are instantiated here, by the functions that name them, which are
//! this crate's exports.

use fixtures_islands_dependency::{Parcel, checksum, label, stamped, summed, tally, update};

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

/// Instantiates the dependency's generic sum at bytes, in this crate's island.
fn summed_bytes(values: &[u8]) -> u64 {
    summed(values)
}

/// And at wider values.
fn summed_words(values: &[u32]) -> u64 {
    summed(values)
}

/// Calls, in this crate's island, what borrows for as long as the program runs.
fn stamp() -> usize {
    stamped("stamp")
}

/// Instantiates the dependency's generic method of its own type, in this crate's island.
fn weighed_in(parcel: &Parcel) -> String {
    parcel.weighed("kg")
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
    println!("{} {}", summed_bytes(b"sum"), summed_words(&[u32::MAX, 1]));
    println!("{} {}", weighed_in(&parcel), stamp());
}
