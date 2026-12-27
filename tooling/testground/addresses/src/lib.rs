//! The parity suite's cases that read the addresses of pointers to values held by value. Which
//! types a crate reads the addresses of decides how it holds every reference to them, so they are a
//! crate of their own, which leaves the rest of the suite holding them as values.

#![feature(closure_track_caller)]

pub mod addresses_mutable;
pub mod addresses_of_owners;
pub mod addresses_shared;
pub mod async_addresses;
pub mod bound_addresses;
pub mod boxes_alike;
pub mod boxes_given_up;
pub mod called_addresses;
pub mod changed_boxes;
pub mod copied_addresses;
pub mod cow_places;
pub mod dangling_buffers;
pub mod element_addresses;
pub mod erased_view_pointers;
pub mod generic_cows;
pub mod generic_pointers;
pub mod lent_addresses;
pub mod linked_lends;
pub mod moved_buffers;
pub mod promoted_borrows;
pub mod ranged_lends;
pub mod raw_addresses;
pub mod std_addresses;
pub mod trait_addresses;
pub mod visited_objects;
