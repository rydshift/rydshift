//! The parity suite's cases for a build that opts in to islands: functions the output language
//! cannot express (or that the build sets aside by name), compiled for the island and called
//! from the generated code, threads that share the island's memory, and the translation
//! decisions a build configures.

#![feature(thread_id_value)]

mod aside;

pub mod crossed_borrowing_records;
pub mod crossed_built;
pub mod crossed_destructors;
pub mod crossed_errors;
pub mod crossed_given_handles;
pub mod crossed_linked;
pub mod crossed_ordered;
pub mod crossed_paths;
pub mod crossed_rows;
pub mod crossed_scalars;
pub mod crossed_sealed;
pub mod crossed_sequences;
pub mod crossed_shapes;
pub mod crossed_threads;
pub mod crossed_types;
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
