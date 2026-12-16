# Memory, layouts and pointers

Sizes and layouts, `std::mem`, pointers, and identity. What each status means is in [the README](README.md).

| Fixture | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| `fixtures::borrowed_wrappers` | held | held | not held | not held |
| `fixtures::composed_layouts` | held | held | not held | not held |
| `fixtures::disjoint_borrows` | held | held | not held | not held |
| `fixtures::element_pointers` | held | held | not held | not held |
| `fixtures::enclosed_sizes` | held | held | not held | not held |
| `fixtures::fat_pointers` | held | held | not held | not held |
| `fixtures::float_bits` | held | held | not held | not held |
| `fixtures::given_addresses` | held | not held | not held | not held |
| `fixtures::framed_layouts` | held | held | not held | not held |
| `fixtures::layout_queries` | held | held | not held | not held |
| `fixtures::lent_slices` | held | held | not held | not held |
| `fixtures::manual_drops` | held | held | not held | not held |
| `fixtures::maybe_uninit` | held | held | not held | not held |
| `fixtures::mem_objects` | held | held | not held | not held |
| `fixtures::mem_places` | held | held | not held | not held |
| `fixtures::mem_runtime_objects` | held | held | not held | not held |
| `fixtures::mutable_addresses` | held | held | not held | not held |
| `fixtures::nested_bits` | held | held | not held | not held |
| `fixtures::shared_addresses` | held | held | not held | not held |
| `fixtures::text_addresses` | not held | held | not held | not held |
| `fixtures::object_sizes` | held | held | not held | not held |
| `fixtures::phantom_markers` | held | held | not held | not held |
| `fixtures::phantom_names` | held | held | not held | not held |
| `fixtures::pinned_slots` | held | held | not held | not held |
| `fixtures::pointer_format` | held | held | not held | not held |
| `fixtures::pointer_identity` | held | held | not held | not held |
| `fixtures::pointer_integers` | held | held | not held | not held |
| `fixtures::raw_objects` | held | held | not held | not held |
| `fixtures::raw_pointers` | held | held | not held | not held |
| `fixtures::replaced_places` | held | held | not held | not held |
| `fixtures::tabled_layouts` | held | held | not held | not held |
| `fixtures::trait_combined_layouts` | held | held | not held | not held |
| `fixtures::trait_impl_sibling_layouts` | held | held | not held | not held |
| `fixtures::trait_own_layouts` | held | held | not held | not held |
| `fixtures::type_id_traits` | held | held | not held | not held |
| `fixtures::type_names` | held | held | not held | not held |
| `fixtures::uninit_slots` | held | held | not held | not held |
| `fixtures::unread_requirements` | held | held | not held | not held |
| `fixtures::unsafe_cells` | held | held | not held | not held |
| `fixtures::unsized_measures` | held | held | not held | not held |
| `fixtures::usize_limits` | held | held | not held | not held |
| `testground_addresses::addresses_mutable` | held | held | not held | not held |
| `testground_addresses::addresses_shared` | held | held | not held | not held |
| `testground::borrows_disjoint` | held | held | not held | not held |
| `testground::deep_bits` | held | held | not held | not held |
| `testground::elements_pointed` | held | held | not held | not held |
| `testground::layout_generics` | held | held | not held | not held |
| `testground::layouts` | held | held | not held | not held |
| `testground::layouts_framed` | held | held | not held | not held |
| `testground::measures_unsized` | held | held | not held | not held |
| `testground::object_layouts` | held | held | not held | not held |
| `testground::places_replaced` | held | held | not held | not held |
| `testground::pointers` | held | held | not held | not held |
| `testground_addresses::raw_addresses` | held | held | not held | not held |
| `testground::raw_identities` | held | held | not held | not held |
| `testground::sizes_enclosed` | held | held | not held | not held |
| `testground::slices_lent` | held | held | not held | not held |
| `testground::slots_pinned` | held | held | not held | not held |
| `testground::slots_uninit` | held | held | not held | not held |
| `testground_addresses::std_addresses` | held | not held | not held | not held |
| `testground::unselected_requirements` | held | held | not held | not held |
| `testground::wide_sizes` | held | held | not held | not held |
| `testground::wrapped_reads` | held | held | not held | not held |
