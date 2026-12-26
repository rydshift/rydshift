//! The parity suite: every behavior the fixture packages check, each written once in the smallest
//! code that shows it. Each module's first line names the fixture modules it covers (`//! Covers:
//! fixtures::drop_scopes, fixtures::drop_moves.`), which `tooling/cli/tests/coverage.rs` holds to
//! every fixture module.

#![feature(
    adt_const_params,
    associated_type_defaults,
    async_fn_track_caller,
    binary_heap_peek_mut_refresh,
    btree_set_entry,
    closure_track_caller,
    command_resolved_envs,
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
    try_trait_v2_residual,
    try_find,
    iterator_try_reduce,
    iterator_try_collect,
    tuple_trait,
    unsized_const_params,
    fn_traits,
    unboxed_closures,
    linked_list_retain,
    linked_list_remove,
    can_vector,
    write_all_vectored,
    core_io_borrowed_buf,
    cstr_bytes,
    read_buf,
    borrowed_buf_init,
    iter_advance_by,
    iter_order_by,
    extend_one,
    exact_size_is_empty,
    iter_is_partitioned,
    iter_partition_in_place,
    proc_macro_expand,
    rt,
    libstd_sys_internals,
    process_setsid,
    unix_send_signal,
    unix_kill_process_group,
    local_waker,
    context_ext,
    waker_fn,
    waker_from_fn_ptr
)]
#![expect(
    internal_features,
    reason = "the standard library's hidden assertion-kind enum is matched, and `begin_panic` called"
)]
#![expect(
    incomplete_features,
    reason = "generic constants, unsized const parameters, deref, guard and never patterns are cases"
)]

// Loaded here, where the gate that names its feature is, so every build of the crate knows it.
extern crate proc_macro;

pub mod account_formats;
pub mod adapters;
pub mod any_objects;
pub mod assignments;
pub mod associated_records;
pub mod basics;
pub mod borrowed_scopes;
pub mod borrows_disjoint;
pub mod bound_impls;
pub mod bound_overrides;
pub mod bound_witnesses;
pub mod bounded_adapters;
pub mod bounded_records;
pub mod bounded_std_impls;
pub mod bounded_std_values;
pub mod broadcast_dimensions;
pub mod buffered;
pub mod c_text;
pub mod callable_objects;
pub mod callable_values;
pub mod callables;
pub mod callables_unwound;
pub mod caller_sites;
pub mod captures;
pub mod cells;
pub mod children;
pub mod children_running;
pub mod cloned_iterators;
pub mod clones;
pub mod clones_into;
pub mod closure_callers;
pub mod closure_ownership;
pub mod closures_awaited;
pub mod collect_sources;
pub mod collected;
pub mod collections_extracted;
pub mod collections_tour;
pub mod comparisons;
pub mod const_projections;
pub mod consumed;
pub mod copies;
pub mod crossed_bounds;
pub mod crossed_iterators;
pub mod crossed_keys;
pub mod crossed_lendings;
pub mod crossed_objects;
pub mod crossed_views;
pub mod deep_bits;
pub mod default_consumers;
pub mod defaulted_iterators;
pub mod deprecated_methods;
pub mod derefs_called;
pub mod discards;
pub mod drop_bounds;
pub mod drop_glue;
pub mod drop_order;
pub mod drops_library;
pub mod elements_pointed;
pub mod enums;
pub mod environment;
pub mod exchanges;
pub mod exit_reports;
pub mod extended_ones;
pub mod family_projections;
pub mod fields_and_names;
pub mod files;
pub mod floats;
pub mod flow;
pub mod format_specs;
pub mod format_writers;
pub mod formatter_output;
pub mod forwarded;
pub mod futures;
pub mod gathered_callers;
pub mod generic_borrows;
pub mod generic_ops;
pub mod generic_values;
pub mod glue_of_projections;
pub mod hash_tables;
pub mod hashing;
pub mod heaps;
pub mod held_callables;
pub mod held_crossings;
pub mod held_descriptors;
pub mod held_objects;
pub mod held_standards;
pub mod held_variants;
pub mod holders_unsized;
pub mod holding_objects;
pub mod homed_items;
pub mod impl_choice;
pub mod index_bounds;
pub mod index_objects;
pub mod inferred_arguments;
pub mod integers;
pub mod interlinked_records;
pub mod io_time;
pub mod irrefutable_patterns;
pub mod items;
pub mod iterables;
pub mod iterated_drops;
pub mod iteration;
pub mod iterator_shapes;
pub mod iterator_states;
pub mod iterators_reassigned;
pub mod keys;
pub mod kit;
pub mod layout_generics;
pub mod layouts;
pub mod layouts_framed;
pub mod lazy_values;
pub mod lent_callables;
pub mod lent_closures;
pub mod lent_objects;
pub mod lent_phases;
pub mod lent_steppers;
pub mod lent_targets;
pub mod lent_writers;
pub mod library;
pub mod lists;
pub mod local_wakers_held;
pub mod made_hashers;
pub mod matching;
pub mod measures_unsized;
pub mod modules;
pub mod moves;
pub mod named_states;
pub mod nested_borrows;
pub mod nested_operators;
pub mod net;
pub mod nonzero;
pub mod nonzero_operators;
pub mod number_methods;
pub mod object_generics;
pub mod object_layouts;
pub mod object_steps;
pub mod objects;
pub mod objects_bound_by_parameters;
pub mod opaque_future_parameters;
pub mod opaque_returns;
pub mod operand_places;
pub mod operator_objects;
pub mod options;
pub mod outputs_of_supertraits;
pub mod own_consumers;
pub mod own_folds;
pub mod owned_containers;
pub mod owned_generics;
pub mod owners_of_files;
pub mod panic_sites;
pub mod parsed_concretely;
pub mod paths_text;
pub mod pattern_places;
pub mod patterns_owned;
pub mod payload_narrowing;
pub mod payload_panics;
pub mod peeked_mut;
pub mod pinned_pointers;
pub mod pinned_projections;
pub mod places;
pub mod places_replaced;
pub mod places_written;
pub mod pointer_keys;
pub mod pointers;
pub mod proc_macros;
pub mod program_values;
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
pub mod ranged_loops;
pub mod ranges;
pub mod raw_identities;
pub mod reached_for_each;
pub mod reached_objects;
pub mod read_buffers;
pub mod rebased_requirements;
pub mod reservations;
pub mod runs;
pub mod runs_debugged;
pub mod self_boxed;
pub mod shared_bounds;
pub mod shunted_collects;
pub mod sizes_enclosed;
pub mod sliced_shapes;
pub mod slices;
pub mod slices_lent;
pub mod slots_pinned;
pub mod slots_uninit;
pub mod small_std_values;
pub mod sorting;
pub mod standard_object_reaches;
pub mod std_bounds_extra;
pub mod std_bounds_tour;
pub mod std_choices;
pub mod std_closures;
pub mod std_fallbacks;
pub mod std_reach;
pub mod std_sequences;
pub mod std_witnesses;
pub mod streams;
pub mod string_capacities;
pub mod supertrait_objects;
pub mod supertrait_records;
pub mod supertrait_views;
pub mod supertraits_of_places;
pub mod sync_state;
pub mod table_growth;
pub mod temporaries;
pub mod text_splices;
pub mod text_steps;
pub mod text_tour;
pub mod thread_exit;
pub mod tracked_callers;
pub mod trait_corners;
pub mod trait_methods;
pub mod trait_values;
pub mod trees;
pub mod tries;
pub mod unselected_requirements;
pub mod unsized_parts;
pub mod vector_capacities;
pub mod vectored;
pub mod vectors_extracted;
pub mod wakers_made;
pub mod wide_sizes;
pub mod windows_arrays;
pub mod wrapped_reads;
pub mod wrapped_sums;
pub mod writers;
