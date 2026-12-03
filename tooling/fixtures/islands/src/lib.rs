//! Parity fixtures for islands: functions TypeScript cannot express, compiled to WebAssembly
//! and called from the generated code. Each `pub mod` is a fixture module, as in `fixtures`.

pub mod island_borrowing_records;
pub mod island_built;
pub mod island_bytes;
pub mod island_capacities;
pub mod island_dependency;
pub mod island_dependency_handles;
pub mod island_enums;
pub mod island_floats;
pub mod island_forced;
pub mod island_handles;
pub mod island_helpers;
pub mod island_impl_handles;
pub mod island_layouts;
pub mod island_linked_records;
pub mod island_methods;
pub mod island_modules;
pub mod island_mutable_borrows;
pub mod island_options;
pub mod island_ordered;
pub mod island_output;
pub mod island_panics;
pub mod island_paths;
pub mod island_places;
pub mod island_pointer_sized;
pub mod island_program;
pub mod island_rows;
pub mod island_scalars;
pub mod island_slices;
pub mod island_statics;
pub mod island_structs;
pub mod island_text;
pub mod island_thread_locals;
pub mod island_tuples_arrays;
pub mod island_wide_integers;
pub mod runtime_kernels;
