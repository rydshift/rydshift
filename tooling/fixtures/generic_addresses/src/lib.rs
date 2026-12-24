//! Parity fixtures of the addresses generic code reads. A crate that reads the address of a
//! pointer to a type parameter may read that of any place, so its generic code places what it
//! makes pointers of, and it is a crate of its own. Each `pub mod` is a fixture module, as in
//! `fixtures`.

pub mod erased_receivers;
pub mod generic_guards;
pub mod generic_places;
pub mod generic_ranges;
pub mod recorded_values;
pub mod stream_offsets;
