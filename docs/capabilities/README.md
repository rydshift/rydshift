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
| Facilities | FileLocks | ChildSetup, FileLocks | none | none |
| Decisions | f32, formatting, holding, imports, runtime, strings | deployment, platform | none | none |

A need a back end does not express is set aside for an island, or rejected where islands are off
(`docs/conventions.md`).

## Held, by area

Each cell is how many of the fixtures the back end builds it is held to.

<!-- capabilities: held -->
| Area | TypeScript | Swift | Kotlin | C# |
| --- | --- | --- | --- | --- |
| [Async](async.md) | 22 of 22 | 22 of 22 | 0 of 22 | 0 of 22 |
| [Boxes, cells and copy-on-write](cells.md) | 9 of 9 | 9 of 9 | 0 of 9 | 0 of 9 |
| [Closures and function values](closures.md) | 40 of 40 | 40 of 40 | 0 of 40 | 0 of 40 |
| [Collections and slices](collections.md) | 68 of 68 | 68 of 68 | 0 of 68 | 0 of 68 |
| [Crates, dependencies and layouts](crates.md) | 49 of 49 | 49 of 49 | 0 of 49 | 0 of 49 |
| [Drops and ownership](drops.md) | 64 of 64 | 64 of 64 | 0 of 64 | 0 of 64 |
| [Expressions, items and values](language.md) | 78 of 78 | 78 of 78 | 0 of 78 | 0 of 78 |
| [Files, processes, I/O and the environment](system.md) | 33 of 33 | 33 of 33 | 0 of 33 | 0 of 33 |
| [Formatting](formatting.md) | 28 of 28 | 28 of 28 | 0 of 28 | 0 of 28 |
| [Integers and floats](numbers.md) | 19 of 19 | 19 of 19 | 0 of 19 | 0 of 19 |
| [Islands](islands.md) | 176 of 176 | 176 of 176 | 0 of 176 | 0 of 176 |
| [Iterators](iterators.md) | 69 of 69 | 69 of 69 | 0 of 69 | 0 of 69 |
| [Memory, layouts and pointers](memory.md) | 91 of 91 | 91 of 91 | 0 of 91 | 0 of 91 |
| [Panics, binaries and exit status](panics.md) | 78 of 78 | 78 of 78 | 0 of 78 | 0 of 78 |
| [Patterns](patterns.md) | 19 of 19 | 19 of 19 | 0 of 19 | 0 of 19 |
| [Platforms and projects](platforms.md) | 19 of 19 | 39 of 39 | n/a | n/a |
| [Rejections](rejections.md) | 44 of 44 | 36 of 36 | 0 of 20 | 0 of 20 |
| [Text](text.md) | 19 of 19 | 19 of 19 | 0 of 19 | 0 of 19 |
| [Threads and atomics](threads.md) | 21 of 21 | 21 of 21 | 0 of 21 | 0 of 21 |
| [Traits, generics and trait objects](traits.md) | 164 of 164 | 164 of 164 | 0 of 164 | 0 of 164 |
| [Translation settings and decisions](settings.md) | 58 of 58 | 44 of 44 | 0 of 42 | 0 of 42 |
| [Whole programs](programs.md) | 42 of 42 | 42 of 42 | 0 of 42 | 0 of 42 |
| Total | 1210 of 1210 | 1208 of 1208 | 0 of 1151 | 0 of 1151 |
<!-- capabilities: end -->
