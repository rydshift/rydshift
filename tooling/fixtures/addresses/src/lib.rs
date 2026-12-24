//! Parity fixtures of the addresses of pointers to values held by value. Which types a crate reads
//! the addresses of decides how it holds every reference to them, so they are a crate of their own,
//! which leaves `fixtures` holding them as values. Each `pub mod` is a fixture module, as in
//! `fixtures`.

pub mod boxed_round_trips;
pub mod boxes_held_alike;
pub mod dangling_elements;
pub mod element_pointers;
pub mod erased_views;
pub mod given_addresses;
pub mod mutable_addresses;
pub mod owner_addresses;
pub mod promoted_constants;
pub mod ranged_addresses;
pub mod raw_objects;
pub mod raw_pointers;
pub mod replaced_places;
pub mod shared_addresses;
