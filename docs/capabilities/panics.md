# Panics, binaries and exit status

Panics and where they are reported, unwinding and aborting, and how a program's `main` ends. What each status means is in [the README](README.md).

| Fixture | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| `fixtures::begun_panics` | held | held | not held | not held |
| `fixtures::bin::binary_cleanup_abort` | held | held | not held | not held |
| `fixtures::bin::binary_drop_panic` | held | held | not held | not held |
| `fixtures::bin::binary_exit_code` | held | held | not held | not held |
| `fixtures::bin::binary_exit_skips_drops` | held | held | not held | not held |
| `fixtures::bin::binary_exit_status` | held | held | not held | not held |
| `fixtures::bin::binary_exit_wraps` | held | held | not held | not held |
| `fixtures::bin::binary_infallible_main` | held | held | not held | not held |
| `fixtures::bin::binary_null_dereference` | held | not held | not held | not held |
| `fixtures::bin::binary_null_reference` | held | not held | not held | not held |
| `fixtures::bin::binary_panic_unwinds` | held | held | not held | not held |
| `fixtures::bin::binary_panic` | held | held | not held | not held |
| `fixtures::bin::binary_partial_line` | held | held | not held | not held |
| `fixtures::bin::binary_process_abort` | held | held | not held | not held |
| `fixtures::bin::binary_result_err` | held | held | not held | not held |
| `fixtures::bin::binary_result_ok` | held | held | not held | not held |
| `fixtures::bin::binary_result_question_mark` | held | held | not held | not held |
| `fixtures::bin::binary_unit` | held | held | not held | not held |
| `fixtures::bin::binary_uses_library` | held | held | not held | not held |
| `fixtures::clone_panics` | held | held | not held | not held |
| `fixtures::closure_panic_drops` | held | held | not held | not held |
| `fixtures::collection_panics` | held | held | not held | not held |
| `fixtures::destructor_panics` | held | held | not held | not held |
| `fixtures::drop_operand_panics` | held | held | not held | not held |
| `fixtures::indexed_track_caller` | held | held | not held | not held |
| `fixtures::integer_overflow_panics` | held | held | not held | not held |
| `fixtures::locations` | held | held | not held | not held |
| `fixtures::std_forwarded_locations` | held | held | not held | not held |
| `fixtures::terminations` | held | held | not held | not held |
| `fixtures::text_slicing_panics` | held | held | not held | not held |
| `fixtures::track_caller_boxed` | held | held | not held | not held |
| `fixtures::track_caller_closures` | held | held | not held | not held |
| `fixtures::track_caller_map` | held | held | not held | not held |
| `fixtures::track_caller_values` | held | held | not held | not held |
| `fixtures::tracked_consumers` | held | held | not held | not held |
| `fixtures::tracked_folds` | held | held | not held | not held |
| `fixtures::unwind_safety` | held | held | not held | not held |
| `fixtures_abort::bin::abort_in_library` | held | held | not held | not held |
| `fixtures_abort::bin::abort_island` | held | held | not held | not held |
| `fixtures_abort::bin::abort_panic` | held | held | not held | not held |
| `fixtures_abort::bin::abort_quiet` | held | held | not held | not held |
| `fixtures_abort::bin::abort_resume_unwind` | held | held | not held | not held |
| `fixtures_abort::bin::abort_thread` | held | held | not held | not held |
| `testground::bin::cleanup_abort` | held | held | not held | not held |
| `testground::bin::drop_panic` | held | held | not held | not held |
| `testground::bin::exit_code` | held | held | not held | not held |
| `testground::bin::exit` | held | held | not held | not held |
| `testground::bin::infallible` | held | held | not held | not held |
| `testground::bin::null_dereference` | held | not held | not held | not held |
| `testground::bin::null_reference` | held | not held | not held | not held |
| `testground::bin::partial_line` | held | held | not held | not held |
| `testground::bin::process_abort` | held | held | not held | not held |
| `testground::bin::question_mark` | held | held | not held | not held |
| `testground::bin::result_err` | held | held | not held | not held |
| `testground::bin::result_ok` | held | held | not held | not held |
| `testground::bin::unwinds` | held | held | not held | not held |
| `testground::bin::uses_library` | held | held | not held | not held |
| `testground::caller_sites` | held | held | not held | not held |
| `testground::exit_reports` | held | held | not held | not held |
| `testground::panic_sites` | held | held | not held | not held |
| `testground::payload_panics` | held | held | not held | not held |
| `testground::thread_exit` | held | held | not held | not held |
| `testground_abort::bin::in_library` | held | held | not held | not held |
| `testground_abort::bin::island` | held | held | not held | not held |
| `testground_abort::bin::panicked` | held | held | not held | not held |
| `testground_abort::bin::quiet` | held | held | not held | not held |
| `testground_abort::bin::resumed` | held | held | not held | not held |
| `testground_abort::bin::thread_panic` | held | held | not held | not held |
