# Async

Async functions and blocks, futures, wakers and pinning. What each status means is in [the README](README.md).

| Fixture | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| `fixtures::async_borrowed_locals` | held | held | not held | not held |
| `fixtures::async_borrows` | held | held | not held | not held |
| `fixtures::async_captures` | held | held | not held | not held |
| `fixtures::async_closures` | held | held | not held | not held |
| `fixtures::async_parameter_drops` | held | held | not held | not held |
| `fixtures::async_steps` | held | held | not held | not held |
| `fixtures::local_wakers` | held | held | not held | not held |
| `fixtures::pin_box_mutation` | held | held | not held | not held |
| `fixtures::pin_maps` | held | held | not held | not held |
| `fixtures::pinned_object_receivers` | held | held | not held | not held |
| `fixtures::poll_values` | held | held | not held | not held |
| `fixtures::recursive_futures` | held | held | not held | not held |
| `fixtures::unpin_projected_fields` | held | held | not held | not held |
| `fixtures::waker_debug` | held | held | not held | not held |
| `fixtures::wakers` | held | held | not held | not held |
| `testground::closures_awaited` | held | held | not held | not held |
| `testground::futures` | held | held | not held | not held |
| `testground::local_wakers_held` | held | held | not held | not held |
| `testground::opaque_future_parameters` | held | held | not held | not held |
| `testground::pinned_pointers` | held | held | not held | not held |
| `testground::pinned_projections` | held | held | not held | not held |
| `testground::wakers_made` | held | held | not held | not held |
