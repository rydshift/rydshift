//! The parity suite: every behavior the fixture packages check, each written once in the
//! smallest code that shows it. Each module's first line names the fixture modules it covers
//! (`//! Covers: fixtures::drop_scopes, fixtures::drop_moves.`), which `tooling/tests/coverage.rs`
//! holds to every fixture module.

#![feature(
    adt_const_params,
    associated_type_defaults,
    async_fn_track_caller,
    binary_heap_peek_mut_refresh,
    btree_set_entry,
    closure_track_caller,
    deref_patterns,
    deref_pure_trait,
    file_buffered,
    freeze,
    generic_const_items,
    guard_patterns,
    never_patterns,
    panic_internals,
    stmt_expr_attributes,
    trait_alias,
    transmutability,
    trusted_len,
    try_trait_v2,
    tuple_trait,
    unsized_const_params
)]
#![expect(
    internal_features,
    reason = "the standard library's hidden assertion-kind enum is matched"
)]
#![expect(
    incomplete_features,
    reason = "generic constants, unsized const parameters, deref, guard and never patterns are cases"
)]

pub mod account_formats;
pub mod adapters;
pub mod any_objects;
pub mod assignments;
pub mod basics;
pub mod bound_impls;
pub mod bound_witnesses;
pub mod buffered;
pub mod callable_values;
pub mod callables;
pub mod caller_sites;
pub mod captures;
pub mod cells;
pub mod cloned_iterators;
pub mod clones;
pub mod closure_ownership;
pub mod collect_sources;
pub mod collected;
pub mod collections_tour;
pub mod comparisons;
pub mod consumed;
pub mod copies;
pub mod default_consumers;
pub mod discards;
pub mod drop_bounds;
pub mod drop_order;
pub mod drops_library;
pub mod enums;
pub mod exchanges;
pub mod fields_and_names;
pub mod files;
pub mod floats;
pub mod flow;
pub mod format_specs;
pub mod format_writers;
pub mod formatter_output;
pub mod forwarded;
pub mod futures;
pub mod generic_ops;
pub mod generic_values;
pub mod hash_tables;
pub mod hashing;
pub mod heaps;
pub mod held_callables;
pub mod held_objects;
pub mod impl_choice;
pub mod integers;
pub mod io_time;
pub mod items;
pub mod iterables;
pub mod iterated_drops;
pub mod iteration;
pub mod iterator_shapes;
pub mod iterator_states;
pub mod keys;
pub mod kit;
pub mod layout_generics;
pub mod layouts;
pub mod lent_closures;
pub mod library;
pub mod matching;
pub mod modules;
pub mod moves;
pub mod net;
pub mod nonzero;
pub mod nonzero_operators;
pub mod number_methods;
pub mod objects;
pub mod operand_places;
pub mod options;
pub mod owned_containers;
pub mod owned_generics;
pub mod panic_sites;
pub mod pattern_places;
pub mod patterns_owned;
pub mod places;
pub mod places_written;
pub mod pointers;
pub mod programs_algorithms;
pub mod programs_console;
pub mod programs_generics;
pub mod programs_graphs;
pub mod programs_machines;
pub mod programs_pipelines;
pub mod programs_records;
pub mod programs_shop;
pub mod programs_structures;
pub mod programs_text;
pub mod programs_types;
pub mod projections_owned;
pub mod ranges;
pub mod reservations;
pub mod slices;
pub mod sorting;
pub mod std_bounds_extra;
pub mod std_bounds_tour;
pub mod std_choices;
pub mod std_closures;
pub mod std_fallbacks;
pub mod std_reach;
pub mod std_sequences;
pub mod std_witnesses;
pub mod string_capacities;
pub mod sync_state;
pub mod table_growth;
pub mod temporaries;
pub mod text_tour;
pub mod thread_exit;
pub mod trait_corners;
pub mod trait_methods;
pub mod trait_values;
pub mod trees;
pub mod tries;
pub mod vector_capacities;
pub mod wide_sizes;
pub mod wrapped_sums;
pub mod writers;
