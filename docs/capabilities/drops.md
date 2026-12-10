# Drops and ownership

Where values are dropped, moved and cleaned up, and in what order. What each status means is in [the README](README.md).

| Fixture | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| `fixtures::cleanup_temporaries` | held | held | not held | not held |
| `fixtures::clone_drops` | held | held | not held | not held |
| `fixtures::closure_part_drops` | held | held | not held | not held |
| `fixtures::collection_drops` | held | held | not held | not held |
| `fixtures::const_destructor` | held | held | not held | not held |
| `fixtures::discarded_parts` | held | held | not held | not held |
| `fixtures::discarded_values` | held | held | not held | not held |
| `fixtures::drop_array_moves` | held | held | not held | not held |
| `fixtures::drop_assignments` | held | held | not held | not held |
| `fixtures::drop_containers` | held | held | not held | not held |
| `fixtures::drop_destructuring` | held | held | not held | not held |
| `fixtures::drop_forgotten` | held | held | not held | not held |
| `fixtures::drop_generation` | held | held | not held | not held |
| `fixtures::drop_glue_bounded` | held | held | not held | not held |
| `fixtures::drop_glue_queries` | held | held | not held | not held |
| `fixtures::drop_labelled_blocks` | held | held | not held | not held |
| `fixtures::drop_moves` | held | held | not held | not held |
| `fixtures::drop_operands` | held | held | not held | not held |
| `fixtures::drop_order_aggregates` | held | held | not held | not held |
| `fixtures::drop_scopes` | held | held | not held | not held |
| `fixtures::drop_temporary_parts` | held | held | not held | not held |
| `fixtures::drop_trait_objects` | held | held | not held | not held |
| `fixtures::drop_wrappers` | held | held | not held | not held |
| `fixtures::from_iterator_drops` | held | held | not held | not held |
| `fixtures::generic_callable_drops` | held | held | not held | not held |
| `fixtures::generic_drops` | held | held | not held | not held |
| `fixtures::inherent_projection_drops` | held | held | not held | not held |
| `fixtures::iterator_adapter_drops` | held | held | not held | not held |
| `fixtures::iterator_default_drops` | held | held | not held | not held |
| `fixtures::iterator_drops` | held | held | not held | not held |
| `fixtures::loop_drops` | held | held | not held | not held |
| `fixtures::object_drop_steps` | held | held | not held | not held |
| `fixtures::option_closure_drops` | held | held | not held | not held |
| `fixtures::ownership_outside_calls` | held | held | not held | not held |
| `fixtures::param_pattern_drops` | held | held | not held | not held |
| `fixtures::partial_moves` | held | held | not held | not held |
| `fixtures::projected_drops` | held | held | not held | not held |
| `fixtures::sort_layout` | held | held | not held | not held |
| `fixtures::std_drop_cells` | held | held | not held | not held |
| `fixtures::std_drop_choices` | held | held | not held | not held |
| `fixtures::std_drop_clone_from` | held | held | not held | not held |
| `fixtures::std_drop_closures_rest` | held | held | not held | not held |
| `fixtures::std_drop_fallbacks` | held | held | not held | not held |
| `fixtures::std_drop_hooks` | held | held | not held | not held |
| `fixtures::std_drop_keyed` | held | held | not held | not held |
| `fixtures::std_drop_options` | held | held | not held | not held |
| `fixtures::std_drop_room` | held | held | not held | not held |
| `fixtures::std_drop_sequences` | held | held | not held | not held |
| `fixtures::sum_drops` | held | held | not held | not held |
| `fixtures::temporary_drops` | held | held | not held | not held |
| `fixtures::temporary_scopes` | held | held | not held | not held |
| `fixtures::trait_default_generic_drop` | held | held | not held | not held |
| `fixtures::trait_default_parameter_drop` | held | held | not held | not held |
| `testground::closure_ownership` | held | held | not held | not held |
| `testground::discards` | held | held | not held | not held |
| `testground::drop_bounds` | held | held | not held | not held |
| `testground::drop_glue` | held | held | not held | not held |
| `testground::drop_order` | held | held | not held | not held |
| `testground::drops_library` | held | held | not held | not held |
| `testground::iterated_drops` | held | held | not held | not held |
| `testground::moves` | held | held | not held | not held |
| `testground::temporaries` | held | held | not held | not held |
