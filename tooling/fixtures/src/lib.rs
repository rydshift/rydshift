#![feature(
    cstr_bytes,
    command_resolved_envs,
    file_buffered,
    adt_const_params,
    min_adt_const_params,
    associated_type_defaults,
    unsized_const_params,
    trait_alias,
    generic_const_items,
    deref_patterns,
    guard_patterns,
    never_patterns,
    deref_pure_trait,
    freeze,
    trusted_len,
    tuple_trait,
    async_fn_track_caller,
    closure_track_caller,
    panic_internals,
    btree_set_entry,
    stmt_expr_attributes,
    binary_heap_peek_mut_refresh,
    try_trait_v2,
    try_trait_v2_residual,
    try_find,
    iterator_try_reduce,
    iterator_try_collect,
    transmutability,
    fn_traits,
    unboxed_closures,
    linked_list_retain,
    linked_list_remove,
    can_vector,
    write_all_vectored,
    core_io_borrowed_buf,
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
    local_waker,
    context_ext,
    waker_fn,
    waker_from_fn_ptr,
    process_setsid,
    unix_send_signal,
    unix_kill_process_group
)]
#![expect(
    internal_features,
    reason = "standard_patterns tests the standard library's hidden assertion-kind enum, and begun_panics calls `begin_panic`"
)]
#![expect(
    incomplete_features,
    reason = "generic constants, string constants, deref, guard and never patterns are fixture subjects"
)]

// Loaded here, where the gate that names its feature is, so every build of the crate knows it.
extern crate proc_macro;

// Basic features test modules
pub mod async_closures;
pub mod concrete_parses;
pub mod console_test;
pub mod constructor_fix_test;
pub mod disjoint_borrows;
pub mod lent_slices;
pub mod mathematical_operations;
pub mod mutable_addresses;
pub mod parameter_bound_objects;
pub mod pinned_slots;
pub mod place_supertraits;
pub mod program_callables;
pub mod projection_glue;
pub mod reassigned_iterators;
pub mod simple_examples;
pub mod static_vs_instance_methods;

// CamelCase conversion test modules
pub mod assignment_operations;
pub mod begun_panics;
pub mod comprehensive_snake_case;
pub mod const_destructor;
pub mod debug_macro;
pub mod simple_debug;
pub mod simple_functions;
pub mod supertrait_outputs;
pub mod template_literal_issues;

// Pattern matching test modules
pub mod hyper_complex;
pub mod if_let_patterns;
pub mod match_expressions;
pub mod option_types;
pub mod parameter_destructuring;
pub mod result_types;

// Structs and enums test modules
pub mod tracked_everywhere;
pub mod uninit_slots;
pub mod unwind_callables;
pub mod user_management;

// Demo showcase test modules
pub mod complete_example;

// Macro inlining test modules
pub mod closure_types_test;
pub mod simple_macro_test;
pub mod slice_pattern_test;
pub mod test_macros;

// Advanced features test module
pub mod advanced_features;
pub mod giga_complex;
pub mod shadowing_test;
pub mod ultra_complex;

// Compiler completion fixtures
pub mod array_windows;
pub mod bound_std_impls;
pub mod bound_std_values;
pub mod bounded_crossings;
pub mod bounded_range_loops;
pub mod buffered_io;
pub mod c_strings;
pub mod child_processes;
pub mod cleanup_temporaries;
pub mod collection_drops;
pub mod collections;
pub mod collections_extract_if;
pub mod control_flow;
pub mod custom_try;
pub mod default_iterators;
pub mod deprecated_error_methods;
pub mod descriptors;
pub mod drop_wrappers;
pub mod dyn_operators;
pub mod env_access;
pub mod eq_assertions;
pub mod error_downcasts;
pub mod file_owners;
pub mod file_system;
pub mod format_failures;
pub mod formatting;
pub mod from_iterator_kinds;
pub mod function_pointer_keys;
pub mod guard_patterns;
pub mod into_iterator_values;
pub mod io_write;
pub mod io_writers;
pub mod ip_addr;
pub mod iterator_bound_overrides;
pub mod iterator_defaults;
pub mod iterator_steps;
pub mod iterator_try_fold;
pub mod iterators;
pub mod layout_queries;
pub mod lazy_cells;
pub mod linked_lists;
pub mod mutable_runs_debug;
pub mod net_addresses;
pub mod never_patterns;
pub mod numerics;
pub mod object_drop_steps;
pub mod object_reaches;
pub mod object_sizes;
pub mod opaque_trait_returns;
pub mod option_result;
pub mod os_paths;
pub mod owner_addresses;
pub mod ownership_outside_calls;
pub mod parse_generic;
pub mod patterns;
pub mod phantom_markers;
pub mod pointer_integers;
pub mod proc_macro_outside;
pub mod process_id;
pub mod range_bounds;
pub mod range_values;
pub mod read_buf_counts;
pub mod running_children;
pub mod self_boxed_objects;
pub mod element_pointers;
pub mod given_addresses;
pub mod shared_addresses;
pub mod text_addresses;
pub mod slice_index_bounds;
pub mod slice_index_objects;
pub mod slice_runs;
pub mod smart_pointers;
pub mod sort_layout;
pub mod standard_streams;
pub mod std_runtime_traits;
pub mod std_values_rest;
pub mod string_extend;
pub mod string_splices;
pub mod strings;
pub mod terminations;
pub mod text_iterators;
pub mod trait_families;
pub mod traits_generics;
pub mod try_operator;
pub mod try_reserve;
pub mod value_semantics;
pub mod vec_extract_if;
pub mod vectored_io;
pub mod zip_debug;

// Open-issue regression fixtures
pub mod issue_collections;
pub mod issue_control_flow;
pub mod issue_cross_module_impl;
pub mod issue_enum_references;
pub mod issue_formatting;
pub mod issue_generics;
pub mod issue_naming;
pub mod issue_numerics;
pub mod issue_patterns;
pub mod issue_value_semantics;

// Realistic whole-program fixtures
pub mod program_algorithms;
pub mod program_async;
pub mod program_async_entries;
pub mod program_bank;
pub mod program_closures;
pub mod program_collections;
pub mod program_graph;
pub mod program_inventory;
pub mod program_iterator_arguments;
pub mod program_iterators;
pub mod program_matrix;
pub mod program_modules;
pub mod program_patterns;
pub mod program_state_machine;
pub mod program_structures;
pub mod program_text;
pub mod program_tokenizer;
pub mod program_types;
pub mod projection_no_type;

// Trait objects: supertraits, upcasting, shared pointers, drops
pub mod trait_objects;
pub mod trusted_len_bound;

// Ownership and scope semantics: generic copies, temporary lifetimes, float text
pub mod const_arguments;
pub mod counted_iterator_objects;
pub mod discarded_values;
pub mod enum_copies;
pub mod enum_discriminants;
pub mod float_formatting;
pub mod generic_callable_drops;
pub mod generic_copy;
pub mod generic_drops;
pub mod generic_references;
pub mod made_reference_bounds;
pub mod made_reference_containers;
pub mod made_reference_objects;
pub mod made_reference_traits;
pub mod made_references;
pub mod ordered_ranges;
pub mod reference_slots;
pub mod splice_drain;
pub mod temporary_scopes;
pub mod trait_default_generic_drop;

// Places and comparisons: checked stores, byte order of text, ordering of options and enums
pub mod comparison_semantics;
pub mod indexed_assignment;
pub mod inout_objects;
pub mod inout_places;

// Values of items: struct update, uses of constants and statics, impls written by macros
pub mod item_values;

// Impl selection: default methods, supertraits, blanket impls, copies through a type parameter
pub mod impl_selection;

// Bounds read through a binder over every lifetime and through a generic associated type
pub mod binder_bounds;

// Traits that extend iterators: defaults over what `Self: Iterator` gives, and impls generic over one
pub mod extension_traits;

// Supertraits: a bound reached through a later supertrait, and through two steps
pub mod operator_supertraits;
pub mod standard_supertraits;
pub mod supertrait_arguments;
pub mod supertrait_names;
pub mod supertrait_paths;

// Option methods on a generic payload
pub mod generic_options;

// Copies by shape with a leaf that is Copy through a supertrait
pub mod copy_shapes;
pub mod cow_text;
pub mod cows;

// Copies by shape of generic structs and enums with nested fields
pub mod copy_nested;

// A copy never runs clone, where Clone and the copy do not agree
pub mod copy_not_clone;

// Mutable patterns through options and references
pub mod mutable_option_patterns;
pub mod option_reference_patterns;

// Rest bindings of slice patterns, written through when bound by mutable reference
pub mod rest_patterns;

// Drops at the end of a scope, for values that are never moved
pub mod drop_scopes;

// Drops of values that are moved or reassigned
pub mod drop_moves;

// Drops of values held as operands, and of the value an assignment replaces
pub mod drop_operand_panics;
pub mod drop_operands;

// Operands keep the value they had when they were evaluated
pub mod operand_order;

// Temporaries are dropped where their scope ends
pub mod temporary_drops;

// A trait whose associated types are bound by itself, as ndarray's dimensions are
pub mod recursive_dimensions;

// RefCell guards release their borrow where they are dropped
pub mod refcell_guards;

// An impl's method that returns a future under other names for the trait method's parameters
pub mod renamed_opaque_parameters;
pub mod replaced_places;

// Associated types bound by their own trait, given as types the same impl is selected for
pub mod self_bound_records;

// Async functions that await themselves and each other through a box
pub mod recursive_futures;

// Boxes: recursive types, values through them, clones, forwarded impls and drops
pub mod box_as_mut;
pub mod boxes;

// Constants and statics, and writes into the elements of local arrays
pub mod constants;

// Bindings by mutable reference, which write the place the pattern matched
pub mod mutable_bindings;

// `std::mem` on places, values forgotten and values dropped where the call is
pub mod mem_places;

// Unwind safety: its markers, and `AssertUnwindSafe` caught, dereferenced and polled
pub mod unwind_safety;

// Methods of a trait generic over their own type parameters
pub mod generic_trait_methods;

// Drops through tuples, options, boxes, vectors, cells and shared pointers
pub mod drop_containers;

// A boxed trait object drops the value it owns
pub mod drop_trait_objects;

// The standard library beyond the programs above: one module per family
pub mod atomics_one_thread;
pub mod io_errors;
pub mod iterator_default_drops;
pub mod locations;
pub mod non_zero;
pub mod non_zero_operators;
pub mod std_cells;
pub mod std_formatters;
pub mod std_numerics;
pub mod std_small_values;
pub mod std_sources;
pub mod std_strings;
pub mod std_times;

// Operator traits, on types of the crate, on numbers and through type parameters
pub mod mutable_reference_records;
pub mod mutable_reference_views;
pub mod mutable_views;
pub mod operator_traits;
pub mod set_operators;

// Ownership: parts moved out of a local, futures and closures that own values, iterators
// that drop what they consume, trait objects behind pointers
pub mod async_borrowed_locals;
pub mod async_borrows;
pub mod async_captures;
pub mod async_parameter_drops;
pub mod async_steps;
pub mod closure_captures;
pub mod closure_clones;
pub mod closure_copies;
pub mod closure_crossings;
pub mod closure_panic_drops;
pub mod closure_part_drops;
pub mod closure_taking_values;
pub mod closure_tuple_clones;
pub mod crossed_holders;
pub mod discarded_parts;
pub mod fat_pointers;
pub mod into_iter_refs;
pub mod iterator_adapter_drops;
pub mod iterator_clones;
pub mod iterator_consumers;
pub mod iterator_crossings;
pub mod iterator_drops;
pub mod iterator_opaque_adapter;
pub mod keyed_crossings;
pub mod lent_crossings;
pub mod local_wakers;
pub mod object_crossings;
pub mod object_placed_rows;
pub mod object_placed_shelves;
pub mod object_placed_wrappers;
pub mod partial_moves;
pub mod projected_drops;
pub mod standard_holders;
pub mod trait_bounds;
pub mod trait_concrete_bounds;
pub mod vec_slices;
pub mod viewed_crossings;
pub mod waker_debug;
pub mod wakers;
pub mod wide_derives;

// Names a program chooses that the generated code also has a use for
pub mod impl_names;
pub mod inherent_projection_drops;
pub mod name_collisions;
pub mod specialized_inherent;

// The pressure-test campaign
pub mod adapted_iterators;
pub mod array_from_fn;
pub mod assignment_order;
pub mod associated_backed_bounds;
pub mod associated_bounded_objects;
pub mod associated_chained_equalities;
pub mod associated_charted_places;
pub mod associated_constant_records;
pub mod associated_contained_objects;
pub mod associated_crate_bounds;
pub mod associated_default_bounds;
pub mod associated_default_records;
pub mod associated_defaulted_methods;
pub mod associated_families;
pub mod associated_generic_defaults;
pub mod associated_glued_objects;
pub mod associated_held_projections;
pub mod associated_iterated_bounds;
pub mod associated_kept_destructors;
pub mod associated_laid_bounds;
pub mod associated_mutated_places;
pub mod associated_name_collision;
pub mod associated_nested_places;
pub mod associated_object_requirements;
pub mod associated_open_items;
pub mod associated_open_projections;
pub mod associated_refixed_objects;
pub mod associated_returned_places;
pub mod associated_shaped_bounds;
pub mod associated_standard_bounds;
pub mod associated_through_parameters;
pub mod associated_type_defaults;
pub mod associated_walked_bounds;
pub mod borrowed_callables;
pub mod borrowed_collection_keys;
pub mod borrowed_wrappers;
pub mod bound_conversions;
pub mod bound_records;
pub mod bound_views;
pub mod boxed_iterators;
pub mod btree_order;
pub mod build_hasher_associated;
pub mod builtin_copy_witnesses;
pub mod callable_bound_steps;
pub mod callable_supertraits;
pub mod capacity_requests;
pub mod clone_drops;
pub mod clone_panics;
pub mod cloned_conversions;
pub mod cloned_into;
pub mod closure_containers;
pub mod collect_fallible;
pub mod collect_shunted;
pub mod collection_hashes;
pub mod collection_keys;
pub mod collection_option_values;
pub mod collection_panics;
pub mod comparison_order;
pub mod composed_layouts;
pub mod concrete_impl_requirements;
pub mod const_values;
pub mod counted_object_receivers;
pub mod cycle_repeats;
pub mod deep_expressions;
pub mod destructor_panics;
pub mod drop_array_moves;
pub mod drop_assignments;
pub mod drop_destructuring;
pub mod drop_forgotten;
pub mod drop_generation;
pub mod drop_glue_bounded;
pub mod drop_glue_queries;
pub mod drop_labelled_blocks;
pub mod drop_order_aggregates;
pub mod drop_temporary_parts;
pub mod enclosed_sizes;
pub mod escape_display;
pub mod extend_one_reserve;
pub mod fieldless_enum_debug;
pub mod float_bits;
pub mod float_classification;
pub mod float_parsing;
pub mod float_parts;
pub mod float_precision_ties;
pub mod float_single_precision;
pub mod fmt_write;
pub mod for_each_reached;
pub mod formatted_objects;
pub mod formatter_debug_builders;
pub mod forwarded_iterator_witnesses;
pub mod framed_layouts;
pub mod from_iterator_drops;
pub mod from_owned_witnesses;
pub mod function_pointer_containers;
pub mod function_values;
pub mod fused_iterator_bound;
pub mod fused_iterator_impl_bound;
pub mod gathered_wrappers;
pub mod gathering_callers;
pub mod generic_items;
pub mod generic_sorts;
pub mod generic_tables;
pub mod generic_trait_objects;
pub mod hash_growth;
pub mod hash_key_comparisons;
pub mod hasher_makers;
pub mod hasher_maps;
pub mod hashers;
pub mod heap_order;
pub mod held_conversions;
pub mod held_object_generics;
pub mod held_supertrait_objects;
pub mod held_trait_objects;
pub mod inclusive_ranges;
pub mod index;
pub mod indexed_track_caller;
pub mod integer_boundaries;
pub mod integer_overflow_panics;
pub mod integer_wide_casts;
pub mod into_iterator_kinds;
pub mod issue_enum_tag_field;
pub mod issue_global_names;
pub mod issue_module_cycles;
pub mod iterator_consumers_rest;
pub mod iterator_debug;
pub mod iterator_protocol;
pub mod iterator_splices;
pub mod iterators_through_borrows;
pub mod library_api;
pub mod library_rest;
pub mod locked_trait_objects;
pub mod loop_drops;
pub mod loop_option_result;
pub mod loop_sources;
pub mod manual_drops;
pub mod map_owned_views;
pub mod mapped_closure_sites;
pub mod marker_adapter_impls;
pub mod maybe_uninit;
pub mod mem_objects;
pub mod mem_runtime_objects;
pub mod module_homes;
pub mod module_visibility;
pub mod narrowed_payloads;
pub mod nested_bits;
pub mod object_slots;
pub mod object_traits;
pub mod operand_order_places;
pub mod option_closure_drops;
pub mod option_from_witness;
pub mod option_result_rest;
pub mod owned_dyn_debug;
pub mod owning_closures;
pub mod param_pattern_drops;
pub mod peek_mut;
pub mod peekable_peek_mut;
pub mod phantom_names;
pub mod pin_box_mutation;
pub mod pin_maps;
pub mod pinned_object_receivers;
pub mod pointer_format;
pub mod pointer_identity;
pub mod poll_values;
pub mod projected_fields;
pub mod proven_patterns;
pub mod radix_formatting;
pub mod raw_objects;
pub mod raw_pointers;
pub mod reference_rebinding;
pub mod relayed_closures;
pub mod size_hints;
pub mod slice_chunks_exact_mut;
pub mod slice_partition_point;
pub mod slice_ranges;
pub mod slice_shapes;
pub mod slice_writer;
pub mod sort_order;
pub mod standard_hints;
pub mod standard_patterns;
pub mod static_mut_state;
pub mod std_borrowed_witnesses;
pub mod std_bounds;
pub mod std_bounds_more;
pub mod std_coverage;
pub mod std_drop_cells;
pub mod std_drop_choices;
pub mod std_drop_clone_from;
pub mod std_drop_closures_rest;
pub mod std_drop_fallbacks;
pub mod std_drop_hooks;
pub mod std_drop_keyed;
pub mod std_drop_options;
pub mod std_drop_room;
pub mod std_drop_sequences;
pub mod std_durations;
pub mod std_error_witnesses;
pub mod std_format_objects;
pub mod std_forwarded_locations;
pub mod std_iterable_witnesses;
pub mod std_object_reaches;
pub mod std_objects;
pub mod std_supertrait_objects;
pub mod std_try_from_char;
pub mod sum_drops;
pub mod sum_wrapped;
pub mod sync_once;
pub mod sync_poisoning;
pub mod tabled_layouts;
pub mod text_boundaries;
pub mod text_case_mapping;
pub mod text_literal_patterns;
pub mod text_slicing_panics;
pub mod text_utf8_conversion;
pub mod thread_local_drops;
pub mod thread_locals;
pub mod to_owned_associated_bound;
pub mod track_caller_boxed;
pub mod track_caller_closures;
pub mod track_caller_map;
pub mod track_caller_values;
pub mod tracked_consumers;
pub mod tracked_folds;
pub mod tracked_library_calls;
pub mod trait_callable_parameter;
pub mod trait_combined_layouts;
pub mod trait_const_arguments;
pub mod trait_default_parameter_drop;
pub mod trait_impl_sibling_layouts;
pub mod trait_object_sized_associated;
pub mod trait_own_consts;
pub mod trait_own_layouts;
pub mod trait_protocol_names;
pub mod trait_repeated_supertraits;
pub mod trait_self_bounds;
pub mod type_id_traits;
pub mod type_names;
pub mod unpin_projected_fields;
pub mod unread_requirements;
pub mod unsafe_cells;
pub mod unsized_arguments;
pub mod unsized_holders;
pub mod unsized_measures;
pub mod usize_limits;
pub mod where_clause_inference;
pub mod wrapping_saturating;
pub mod writer_limits;
