# Crates, dependencies and layouts

Crates that depend on others, builds against published dependencies, and the files each build writes. What each status means is in [the README](README.md).

| Fixture | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| `crates::file_modules` | held | held | not held | not held |
| `crates::library_and_binary` | held | held | not held | not held |
| `crates::no_island` | held | held | not held | not held |
| `crates::reexported_modules` | held | held | not held | not held |
| `crates::taken_names` | held | held | not held | not held |
| `fixtures_deferred_supported::process_dependency` | held | held | not held | not held |
| `fixtures_dependency_same_version::identities` | held | held | not held | not held |
| `fixtures_dependent::across_associated` | held | held | not held | not held |
| `fixtures_dependent::across_crates` | held | held | not held | not held |
| `fixtures_dependent::awaited` | held | held | not held | not held |
| `fixtures_dependent::bin::dependent_tool` | held | held | not held | not held |
| `fixtures_dependent::boxes_across` | held | held | not held | not held |
| `fixtures_dependent::deps` | held | held | not held | not held |
| `fixtures_dependent::held_across` | held | held | not held | not held |
| `fixtures_dependent::placed_across` | held | held | not held | not held |
| `fixtures_dependent::portable_layouts` | held | held | not held | not held |
| `fixtures_dependent::private_glue` | held | held | not held | not held |
| `fixtures_dependent::projected_across` | held | held | not held | not held |
| `fixtures_dependent::references_across` | held | held | not held | not held |
| `fixtures_dependent::references_published` | held | held | not held | not held |
| `fixtures_dependent::relayed_across` | held | held | not held | not held |
| `fixtures_dependent::published` | held | held | not held | not held |
| `fixtures_dependent::published_forms` | held | held | not held | not held |
| `fixtures_dependent::reexported_paths` | held | held | not held | not held |
| `fixtures_dependent::sealed_across` | held | held | not held | not held |
| `fixtures_dependent::sorted_callbacks` | held | held | not held | not held |
| `fixtures_dependent::tracked_impl` | held | held | not held | not held |
| `fixtures_edition2021::edition_tail_temporaries` | held | held | not held | not held |
| `fixtures_islands_released::island_cells_beside` | held | held | not held | not held |
| `fixtures_islands_released::island_reexported_generics` | held | held | not held | not held |
| `fixtures_islands_released::island_reexported_releases` | held | held | not held | not held |
| `fixtures_islands_released::island_releases` | held | held | not held | not held |
| `fixtures_islands_released::published` | held | held | not held | not held |
| `testground_dependent::associated_beside` | held | held | not held | not held |
| `testground_dependent::bin::reaching_tool` | held | held | not held | not held |
| `testground_dependent::boxes_beside` | held | held | not held | not held |
| `testground_dependent::deps_beside` | held | held | not held | not held |
| `testground_dependent::glued_beside` | held | held | not held | not held |
| `testground_dependent::held_across_beside` | held | held | not held | not held |
| `testground_dependent::placed_beside` | held | held | not held | not held |
| `testground_dependent::published` | held | held | not held | not held |
| `testground_dependent::reached` | held | held | not held | not held |
| `testground_dependent::reexports_beside` | held | held | not held | not held |
| `testground_dependent::relays_beside` | held | held | not held | not held |
| `testground_islands_released::cells_lent_beside` | held | held | not held | not held |
| `testground_islands_released::published` | held | held | not held | not held |
| `testground_islands_released::reexported_beside` | held | held | not held | not held |
| `testground_islands_released::reexported_generics` | held | held | not held | not held |
| `testground_islands_released::released_beside` | held | held | not held | not held |
