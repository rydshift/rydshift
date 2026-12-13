# Capabilities

What each back end translates, as the conformance runner checks it. These tables are what the
runner reads: a fixture whose row says `held` for a back end is built, run and compared for it on
every run, and a fixture whose row says anything else is not.

- `held`: the runner checks it for the back end, and a failure fails the run.
- `not held`: the back end builds the suite the fixture is in, but is not checked on it. Each is a
  gap in the back end.
- `n/a`: the back end does not build it. Its suite is of a platform the back end does not reach,
  of a decision it does not declare or of a facility its output has no access to; or it is a
  reject fixture that names another back end.

The runner refuses to run when a fixture has no row, when a row names no fixture, and when a row
says `n/a` for a back end that builds the fixture or anything else for one that does not. It also
compares each back end's column of the table below with what the back end's plugin says of
itself. `pixi run test:unit` checks the rows against the tree and the totals against the rows.

Kotlin and C# are stubs: each refuses every crate, island and package, and the runner does not
run them.

## What each back end declares

| Declared | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| Platforms | Web | Apple | none | none |
| Needs expressed | LayoutQuery, RawPointer | LayoutQuery, RawPointer, Threads | none | none |
| Facilities | FileLocks | FileLocks | none | none |
| Decisions | f32, formatting, holding, imports, runtime, strings | deployment, platform | none | none |

A need a back end does not express is set aside for an island, or rejected where islands are off
(`docs/conventions.md`).

## Held, by area

Each cell is how many of the fixtures the back end builds it is held to.

<!-- capabilities: held -->
| Area | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| [Async](async.md) | 16 of 16 | 16 of 16 | 0 of 16 | 0 of 16 |
| [Boxes, cells and copy-on-write](cells.md) | 9 of 9 | 9 of 9 | 0 of 9 | 0 of 9 |
| [Closures and function values](closures.md) | 37 of 37 | 37 of 37 | 0 of 37 | 0 of 37 |
| [Collections and slices](collections.md) | 62 of 62 | 62 of 62 | 0 of 62 | 0 of 62 |
| [Crates, dependencies and layouts](crates.md) | 31 of 31 | 31 of 31 | 0 of 31 | 0 of 31 |
| [Drops and ownership](drops.md) | 62 of 62 | 62 of 62 | 0 of 62 | 0 of 62 |
| [Expressions, items and values](language.md) | 76 of 76 | 76 of 76 | 0 of 76 | 0 of 76 |
| [Files, processes, I/O and the environment](system.md) | 27 of 27 | 27 of 27 | 0 of 27 | 0 of 27 |
| [Formatting](formatting.md) | 22 of 22 | 22 of 22 | 0 of 22 | 0 of 22 |
| [Integers and floats](numbers.md) | 19 of 19 | 19 of 19 | 0 of 19 | 0 of 19 |
| [Islands](islands.md) | 114 of 114 | 114 of 114 | 0 of 114 | 0 of 114 |
| [Iterators](iterators.md) | 66 of 66 | 66 of 66 | 0 of 66 | 0 of 66 |
| [Memory, layouts and pointers](memory.md) | 37 of 37 | 37 of 37 | 0 of 37 | 0 of 37 |
| [Panics, binaries and exit status](panics.md) | 72 of 72 | 72 of 72 | 0 of 72 | 0 of 72 |
| [Patterns](patterns.md) | 19 of 19 | 19 of 19 | 0 of 19 | 0 of 19 |
| [Platforms and projects](platforms.md) | 18 of 18 | 39 of 39 | n/a | n/a |
| [Rejections](rejections.md) | 55 of 55 | 47 of 47 | 0 of 30 | 0 of 30 |
| [Text](text.md) | 17 of 17 | 17 of 17 | 0 of 17 | 0 of 17 |
| [Threads and atomics](threads.md) | 20 of 20 | 20 of 20 | 0 of 20 | 0 of 20 |
| [Traits, generics and trait objects](traits.md) | 152 of 152 | 152 of 152 | 0 of 152 | 0 of 152 |
| [Translation settings and decisions](settings.md) | 36 of 36 | 21 of 21 | 0 of 20 | 0 of 20 |
| [Whole programs](programs.md) | 42 of 42 | 42 of 42 | 0 of 42 | 0 of 42 |
| Total | 1009 of 1009 | 1007 of 1007 | 0 of 950 | 0 of 950 |
<!-- capabilities: end -->
