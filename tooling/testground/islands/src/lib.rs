//! The parity suite's cases for a build that opts in to islands: functions the output language
//! cannot express (or that the build sets aside by name), compiled for the island and called
//! from the generated code, threads that share the island's memory, and the translation
//! decisions a build configures.

#![feature(closure_track_caller, const_trait_impl, thread_id_value)]

// The crate names itself as its dependents do, as `syn` does, which leaves `crate` the root in
// what is written into the island.
extern crate self as testground_islands;

mod aside;

pub mod crossed_adapted;
pub mod crossed_addresses;
pub mod crossed_borrowing_records;
pub mod crossed_borrows;
pub mod crossed_boxes;
pub mod crossed_built;
pub mod crossed_cells;
pub mod crossed_cells_changing;
pub mod crossed_cells_referring;
pub mod crossed_closures;
pub mod crossed_collections;
pub mod crossed_counted_receivers;
pub mod crossed_destructors;
pub mod crossed_editions;
pub mod crossed_environment;
pub mod crossed_errors;
pub mod crossed_failures;
pub mod crossed_generic_handles;
pub mod crossed_generics;
pub mod crossed_given_handles;
pub mod crossed_given_references;
pub mod crossed_going_home;
pub mod crossed_hashed;
pub mod crossed_held_handles;
pub mod crossed_held_references;
pub mod crossed_homes_away;
pub mod crossed_hosted;
pub mod crossed_in_bodies;
pub mod crossed_kept_proxies;
pub mod crossed_kept_references;
pub mod crossed_lent_beside;
pub mod crossed_lent_to_methods;
pub mod crossed_linked;
pub mod crossed_marked;
pub mod crossed_mutable_answers;
pub mod crossed_numbering;
pub mod crossed_ordered;
pub mod crossed_ordered_in_islands;
pub mod crossed_overridden_defaults;
pub mod crossed_paths;
pub mod crossed_placed;
pub mod crossed_random;
pub mod crossed_reexports;
pub mod crossed_replaced;
pub mod crossed_rows;
pub mod crossed_scalars;
pub mod crossed_sealed;
pub mod crossed_sequences;
pub mod crossed_shapes;
pub mod crossed_shared;
pub mod crossed_shared_objects;
pub mod crossed_shared_receivers;
pub mod crossed_shared_runs;
pub mod crossed_sync_cells;
pub mod crossed_system;
pub mod crossed_taken_handles;
pub mod crossed_threads;
pub mod crossed_tokio;
pub mod crossed_types;
pub mod crossed_value_callables;
pub mod crossed_value_generics;
pub mod crossed_writers;
pub mod decisions;
pub mod forced_aside;
pub mod generic_channels;
pub mod held_by_impls;
pub mod held_in_island;
pub mod island_crates;
pub mod island_held_state;
pub mod island_reach;
pub mod island_reports;
pub mod lent_mutably;
pub mod spun_threads;
pub mod thread_panics;
pub mod thread_state;
