# Traits, generics and trait objects

Traits, impls and how a call selects one, generic code, associated types and trait objects. What each status means is in [the README](README.md).

| Fixture | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| `fixtures::associated_backed_bounds` | held | held | not held | not held |
| `fixtures::associated_bounded_objects` | held | held | not held | not held |
| `fixtures::associated_chained_equalities` | held | held | not held | not held |
| `fixtures::associated_charted_places` | held | held | not held | not held |
| `fixtures::associated_constant_records` | held | held | not held | not held |
| `fixtures::associated_contained_objects` | held | held | not held | not held |
| `fixtures::associated_crate_bounds` | held | held | not held | not held |
| `fixtures::associated_default_bounds` | held | held | not held | not held |
| `fixtures::associated_default_records` | held | held | not held | not held |
| `fixtures::associated_defaulted_methods` | held | held | not held | not held |
| `fixtures::associated_families` | held | not held | not held | not held |
| `fixtures::associated_generic_defaults` | held | held | not held | not held |
| `fixtures::associated_glued_objects` | held | held | not held | not held |
| `fixtures::associated_held_projections` | held | held | not held | not held |
| `fixtures::associated_iterated_bounds` | held | held | not held | not held |
| `fixtures::associated_kept_destructors` | held | held | not held | not held |
| `fixtures::associated_laid_bounds` | held | held | not held | not held |
| `fixtures::associated_mutated_places` | held | held | not held | not held |
| `fixtures::associated_name_collision` | held | held | not held | not held |
| `fixtures::associated_nested_places` | held | held | not held | not held |
| `fixtures::associated_object_requirements` | held | held | not held | not held |
| `fixtures::associated_open_items` | held | held | not held | not held |
| `fixtures::associated_open_projections` | held | held | not held | not held |
| `fixtures::associated_refixed_objects` | held | held | not held | not held |
| `fixtures::associated_returned_places` | held | held | not held | not held |
| `fixtures::associated_shaped_bounds` | held | held | not held | not held |
| `fixtures::associated_standard_bounds` | held | held | not held | not held |
| `fixtures::associated_through_parameters` | held | held | not held | not held |
| `fixtures::associated_type_defaults` | held | held | not held | not held |
| `fixtures::associated_walked_bounds` | held | held | not held | not held |
| `fixtures::binder_bounds` | held | held | not held | not held |
| `fixtures::bound_conversions` | held | held | not held | not held |
| `fixtures::bound_records` | held | not held | not held | not held |
| `fixtures::bound_std_impls` | held | held | not held | not held |
| `fixtures::bound_std_values` | held | held | not held | not held |
| `fixtures::bound_views` | held | held | not held | not held |
| `fixtures::builtin_copy_witnesses` | held | held | not held | not held |
| `fixtures::concrete_impl_requirements` | held | held | not held | not held |
| `fixtures::counted_object_receivers` | held | held | not held | not held |
| `fixtures::dyn_operators` | held | held | not held | not held |
| `fixtures::extension_traits` | held | held | not held | not held |
| `fixtures::generic_copy` | held | held | not held | not held |
| `fixtures::generic_items` | held | held | not held | not held |
| `fixtures::generic_options` | held | held | not held | not held |
| `fixtures::generic_references` | held | held | not held | not held |
| `fixtures::generic_trait_methods` | held | held | not held | not held |
| `fixtures::generic_trait_objects` | held | held | not held | not held |
| `fixtures::held_conversions` | held | held | not held | not held |
| `fixtures::held_supertrait_objects` | held | held | not held | not held |
| `fixtures::held_trait_objects` | held | held | not held | not held |
| `fixtures::impl_names` | held | held | not held | not held |
| `fixtures::impl_selection` | held | held | not held | not held |
| `fixtures::inout_objects` | held | held | not held | not held |
| `fixtures::issue_cross_module_impl` | held | held | not held | not held |
| `fixtures::issue_generics` | held | held | not held | not held |
| `fixtures::mutable_reference_records` | held | held | not held | not held |
| `fixtures::mutable_reference_views` | held | held | not held | not held |
| `fixtures::mutable_views` | held | held | not held | not held |
| `fixtures::object_placed_rows` | held | held | not held | not held |
| `fixtures::object_placed_shelves` | held | held | not held | not held |
| `fixtures::object_placed_wrappers` | held | held | not held | not held |
| `fixtures::object_reaches` | held | held | not held | not held |
| `fixtures::object_traits` | held | held | not held | not held |
| `fixtures::opaque_trait_returns` | held | held | not held | not held |
| `fixtures::operator_supertraits` | held | held | not held | not held |
| `fixtures::operator_traits` | held | held | not held | not held |
| `fixtures::parse_generic` | held | held | not held | not held |
| `fixtures::projected_fields` | held | held | not held | not held |
| `fixtures::projection_no_type` | held | held | not held | not held |
| `fixtures::renamed_opaque_parameters` | held | not held | not held | not held |
| `fixtures::self_bound_records` | held | held | not held | not held |
| `fixtures::self_boxed_objects` | held | not held | not held | not held |
| `fixtures::specialized_inherent` | held | held | not held | not held |
| `fixtures::standard_supertraits` | held | held | not held | not held |
| `fixtures::std_borrowed_witnesses` | held | held | not held | not held |
| `fixtures::std_bounds` | held | held | not held | not held |
| `fixtures::std_bounds_more` | held | held | not held | not held |
| `fixtures::std_coverage` | held | held | not held | not held |
| `fixtures::std_error_witnesses` | held | held | not held | not held |
| `fixtures::std_formatters` | held | held | not held | not held |
| `fixtures::std_iterable_witnesses` | held | held | not held | not held |
| `fixtures::std_object_reaches` | held | held | not held | not held |
| `fixtures::std_objects` | held | held | not held | not held |
| `fixtures::std_runtime_traits` | held | held | not held | not held |
| `fixtures::std_sources` | held | held | not held | not held |
| `fixtures::std_supertrait_objects` | held | held | not held | not held |
| `fixtures::supertrait_arguments` | held | not held | not held | not held |
| `fixtures::supertrait_names` | held | not held | not held | not held |
| `fixtures::supertrait_paths` | held | held | not held | not held |
| `fixtures::trait_bounds` | held | held | not held | not held |
| `fixtures::trait_concrete_bounds` | held | held | not held | not held |
| `fixtures::trait_const_arguments` | held | held | not held | not held |
| `fixtures::trait_families` | held | held | not held | not held |
| `fixtures::trait_object_sized_associated` | held | held | not held | not held |
| `fixtures::trait_objects` | held | held | not held | not held |
| `fixtures::trait_own_consts` | held | held | not held | not held |
| `fixtures::trait_protocol_names` | held | held | not held | not held |
| `fixtures::trait_repeated_supertraits` | held | held | not held | not held |
| `fixtures::trait_self_bounds` | held | held | not held | not held |
| `fixtures::traits_generics` | held | held | not held | not held |
| `fixtures::try_operator` | held | held | not held | not held |
| `fixtures::where_clause_inference` | held | not held | not held | not held |
| `testground::any_objects` | held | held | not held | not held |
| `testground::associated_records` | held | held | not held | not held |
| `testground::bound_impls` | held | held | not held | not held |
| `testground::bound_overrides` | held | held | not held | not held |
| `testground::bound_witnesses` | held | held | not held | not held |
| `testground::bounded_records` | held | not held | not held | not held |
| `testground::bounded_std_impls` | held | held | not held | not held |
| `testground::bounded_std_values` | held | held | not held | not held |
| `testground::const_projections` | held | held | not held | not held |
| `testground::family_projections` | held | not held | not held | not held |
| `testground::generic_ops` | held | held | not held | not held |
| `testground::generic_values` | held | held | not held | not held |
| `testground::held_objects` | held | held | not held | not held |
| `testground::held_standards` | held | held | not held | not held |
| `testground::holding_objects` | held | held | not held | not held |
| `testground::impl_choice` | held | held | not held | not held |
| `testground::inferred_arguments` | held | not held | not held | not held |
| `testground::interlinked_records` | held | held | not held | not held |
| `testground::objects` | held | held | not held | not held |
| `testground::opaque_returns` | held | held | not held | not held |
| `testground::operator_objects` | held | held | not held | not held |
| `testground::reached_objects` | held | held | not held | not held |
| `testground::rebased_requirements` | held | held | not held | not held |
| `testground::self_boxed` | held | not held | not held | not held |
| `testground::standard_object_reaches` | held | held | not held | not held |
| `testground::std_bounds_extra` | held | held | not held | not held |
| `testground::std_bounds_tour` | held | held | not held | not held |
| `testground::std_choices` | held | held | not held | not held |
| `testground::std_fallbacks` | held | held | not held | not held |
| `testground::std_reach` | held | held | not held | not held |
| `testground::std_sequences` | held | held | not held | not held |
| `testground::std_witnesses` | held | held | not held | not held |
| `testground::supertrait_objects` | held | not held | not held | not held |
| `testground::supertrait_records` | held | not held | not held | not held |
| `testground::supertrait_views` | held | held | not held | not held |
| `testground::trait_corners` | held | held | not held | not held |
| `testground::trait_methods` | held | held | not held | not held |
| `testground::trait_values` | held | held | not held | not held |
