# Boxes, cells and copy-on-write

`Box`, the cells, lazy values and `Cow`. What each status means is in [the README](README.md).

| Fixture | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| `fixtures::box_as_mut` | held | held | not held | not held |
| `fixtures::boxes` | held | held | not held | not held |
| `fixtures::cows` | held | held | not held | not held |
| `fixtures::lazy_cells` | held | held | not held | not held |
| `fixtures::refcell_guards` | held | held | not held | not held |
| `fixtures::smart_pointers` | held | held | not held | not held |
| `fixtures::std_cells` | held | held | not held | not held |
| `testground::cells` | held | held | not held | not held |
| `testground::lazy_values` | held | held | not held | not held |
