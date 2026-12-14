//! Island functions of a dependency, reached from this crate's translated code and from one of
//! its own island functions: they run in this crate's island, with one copy of the dependency's
//! statics. Its generic ones are instantiated here, by the functions that name them, which are
//! this crate's exports. A function of it that cannot be translated sets what calls it aside, to
//! run in the island, where the dependency is compiled as it is. So is a dependency nothing is
//! written into, whose generic code holds only where traits are proved as stable Rust does.

use fixtures_islands_dependency::{
    Parcel, allocated_bits, allocator, checksum, label, stamped, summed, tally, update,
};
use fixtures_islands_plain_dependency::shared_total;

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

/// Calls what the dependency could not translate, which this crate's island calls as it is.
fn allocated_by(word: &str) -> String {
    allocator(word)
}

/// Calls generic code of the dependency that makes a function a value and fails with what it
/// calls: the instance runs in the island, and nothing translated holds its values.
fn allocated_width() -> String {
    allocated_bits::<u16>()
}

/// Totals through a dependency nothing is written into, which this crate's island compiles as
/// cargo asks: its generic code holds only where traits are proved as stable Rust proves them.
fn plain_total(values: Vec<u32>) -> u32 {
    set_aside!();
    shared_total(values)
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
    println!("{}", allocated_by("named"));
    println!("{}", allocated_width());
    println!("{}", plain_total(vec![1, 2, 3]));
}
