//! Covers: fixtures_islands::island_reexports.
//! What a module re-exports of crates with island functions: one by name, which is called through
//! the island at this path as at its own, with the type it takes, and each crate whole, a generic
//! function an export of the island cannot be among what it holds.

mod declared {
    use super::{Parcel, checksum, kept, update};

    pub fn main() {
        println!("{}", checksum(b"carried"));
        let parcel = update(Parcel {
            count: 8,
            label: String::from("boxed"),
        });
        println!("{} {}", parcel.count, parcel.label);
        println!("{}", kept::summed(&[1_u8, 2, 3]));
        println!("{}", kept::tally(5));
        println!("{}", kept::tally(6));
    }
}

pub use declared::main;
pub use fixtures_islands_dependency as kept;
pub use fixtures_islands_dependency::{Parcel, checksum, update};
pub use fixtures_islands_handle_dependency as handled;
