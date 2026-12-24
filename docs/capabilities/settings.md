# Translation settings and decisions

Suites built with a setting of `rydshift.toml`, or with a decision only some back ends declare. What each status means is in [the README](README.md).

| Fixture | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| `fixtures_bigint::beyond_numbers` | held | n/a | n/a | n/a |
| `fixtures_bigint::integer_crossings` | held | n/a | n/a | n/a |
| `fixtures_bigint::room_by_bytes` | held | n/a | n/a | n/a |
| `fixtures_capacity::deque_heap_capacity` | held | held | not held | not held |
| `fixtures_capacity::string_capacity` | held | held | not held | not held |
| `fixtures_capacity::string_extend_capacity` | held | held | not held | not held |
| `fixtures_capacity::vec_capacity` | held | held | not held | not held |
| `fixtures_capacity_binary::bin::capacity_reader` | held | held | not held | not held |
| `fixtures_capacity_binary::roomy` | held | held | not held | not held |
| `fixtures_decided::single` | held | n/a | n/a | n/a |
| `fixtures_decided::template` | held | n/a | n/a | n/a |
| `fixtures_numbers::checked_scope` | held | n/a | n/a | n/a |
| `fixtures_numbers::narrow_operators` | held | n/a | n/a | n/a |
| `fixtures_numbers::standard_library` | held | n/a | n/a | n/a |
| `fixtures_numbers::wide_crossings` | held | n/a | n/a | n/a |
| `fixtures_numbers::wide_integers` | held | n/a | n/a | n/a |
| `fixtures_strings::ascii_offsets` | held | n/a | n/a | n/a |
| `fixtures_generic_addresses::erased_receivers` | held | held | not held | not held |
| `fixtures_generic_addresses::generic_guards` | held | held | not held | not held |
| `fixtures_generic_addresses::generic_places` | held | held | not held | not held |
| `fixtures_generic_addresses::generic_ranges` | held | held | not held | not held |
| `fixtures_generic_addresses::recorded_values` | held | held | not held | not held |
| `fixtures_generic_addresses::stream_offsets` | held | held | not held | not held |
| `fixtures_text_addresses::byte_closures` | held | held | not held | not held |
| `fixtures_text_addresses::closure_text` | held | held | not held | not held |
| `fixtures_text_addresses::kept_buffers` | held | held | not held | not held |
| `fixtures_text_addresses::lent_text` | held | held | not held | not held |
| `fixtures_text_addresses::text_addresses` | held | held | not held | not held |
| `fixtures_text_addresses::text_made` | held | held | not held | not held |
| `fixtures_text_addresses::text_pieces` | held | held | not held | not held |
| `fixtures_translation::bounds` | held | held | not held | not held |
| `fixtures_translation::by_attribute` | held | held | not held | not held |
| `fixtures_translation::by_item` | held | held | not held | not held |
| `fixtures_translation::by_table` | held | held | not held | not held |
| `fixtures_translation::unchecked` | held | held | not held | not held |
| `fixtures_wide_atomics::wide_atomics` | held | held | not held | not held |
| `fixtures_wrapping::wrapping_operators` | held | held | not held | not held |
| `fixtures_wrapping::wrapping_std_methods` | held | held | not held | not held |
| `testground_capacity_binary::bin::room_reader` | held | held | not held | not held |
| `testground_capacity_binary::room_made` | held | held | not held | not held |
| `testground_child_setup::child_setup` | n/a | held | n/a | n/a |
| `testground_computed_consts::computed_constants` | held | held | not held | not held |
| `testground_computed_consts::computed_elsewhere` | held | held | not held | not held |
| `testground_decided::decided_formats` | held | n/a | n/a | n/a |
| `testground_decided::utf16_offsets` | held | n/a | n/a | n/a |
| `testground_file_locks::file_locks` | held | held | n/a | n/a |
| `testground_numbers::held_checked` | held | n/a | n/a | n/a |
| `testground_numbers::held_numbers` | held | n/a | n/a | n/a |
| `testground_text_addresses::bytes_called` | held | held | not held | not held |
| `testground_text_addresses::closure_text_placed` | held | held | not held | not held |
| `testground_text_addresses::kept_buffers_placed` | held | held | not held | not held |
| `testground_text_addresses::lent_to_closures` | held | held | not held | not held |
| `testground_text_addresses::text_lent_placed` | held | held | not held | not held |
| `testground_text_addresses::text_made_placed` | held | held | not held | not held |
| `testground_text_addresses::text_pieces_placed` | held | held | not held | not held |
| `testground_text_addresses::text_placed` | held | held | not held | not held |
| `testground_wide_atomics::wide_atomic_ops` | held | held | not held | not held |
| `testground_wrapping::later_temporaries` | held | held | not held | not held |
| `testground_wrapping::wrapped_arithmetic` | held | held | not held | not held |
