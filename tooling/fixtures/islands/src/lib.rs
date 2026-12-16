//! Parity fixtures for islands: functions TypeScript cannot express, compiled to WebAssembly
//! and called from the generated code. Each `pub mod` is a fixture module, as in `fixtures`.

#![feature(gethostname, ipv6_hop_limit)]

// The crate names itself as its dependents do, as `syn` does, which leaves `crate` the root in
// what is written into the island.
extern crate self as fixtures_islands;

pub mod island_addresses;
pub mod island_borrowing_records;
pub mod island_borrows;
pub mod island_built;
pub mod island_bytes;
pub mod island_capacities;
pub mod island_cells;
pub mod island_closures;
pub mod island_counted_receivers;
pub mod island_dependency;
pub mod island_dependency_handles;
pub mod island_destructors;
pub mod island_editions;
pub mod island_enums;
pub mod island_environment;
pub mod island_errors;
pub mod island_failures;
pub mod island_files;
pub mod island_floats;
pub mod island_forced;
pub mod island_generic_handles;
pub mod island_generics;
pub mod island_given_handles;
pub mod island_going_home;
pub mod island_handles;
pub mod island_hashed;
pub mod island_held_handles;
pub mod island_helpers;
pub mod island_hosted;
pub mod island_impl_handles;
pub mod island_kept_proxies;
pub mod island_kept_references;
pub mod island_layouts;
pub mod island_lent_to_methods;
pub mod island_numbering;
pub mod island_placed;
pub mod island_linked_records;
pub mod island_marked;
pub mod island_methods;
pub mod island_modules;
pub mod island_multicast;
pub mod island_mutable_borrows;
pub mod island_no_std;
pub mod island_options;
pub mod island_ordered;
pub mod island_ordered_in_islands;
pub mod island_output;
pub mod island_panics;
pub mod island_paths;
pub mod island_places;
pub mod island_pointer_sized;
pub mod island_processes;
pub mod island_program;
pub mod island_random;
pub mod island_reexports;
pub mod island_replaced;
pub mod island_rows;
pub mod island_scalars;
pub mod island_sealed_records;
pub mod island_sequences;
pub mod island_shared;
pub mod island_shared_objects;
pub mod island_shared_receivers;
pub mod island_slices;
pub mod island_sockets;
pub mod island_statics;
pub mod island_structs;
pub mod island_system;
pub mod island_taken_handles;
pub mod island_text;
pub mod island_thread_locals;
pub mod island_tokio;
pub mod island_tuples_arrays;
pub mod island_unsized_handles;
pub mod island_value_callables;
pub mod island_value_generics;
pub mod island_wide_integers;
pub mod island_writers;
pub mod runtime_kernels;
