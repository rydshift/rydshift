# What an island stands on

## `rydshift_island/`

What a crate with islands stands on. `src/support.rs` runs an
island function for an export, catches a panic with its message and every destructor run,
and hands the host what was written. Its panic hook prints nothing on a thread running an
island function for its caller: the program reports the panic that reaches it, and one the
island catches itself is silent. A native island compiled to abort ends the process where it
panics, so it reports the panic itself, on the thread the host named through `name_thread`
(the name and the identifier its own report would print), which std, never having started the
host's threads, does not know. A thread the island spawned reports its panics through the
hook it found, as Rust's does (`tests/hook.rs`, in a process of its own). `src/wire/` is
the island's half of the byte codec (`mod.rs`), how an export lends a function what the
function borrows (`lend.rs`: `Lent`, and `LentMut` for what it borrows to change), and the
handles of values that stay in the island (`handle.rs`). The compiler writes the support
into the crate an island is compiled from as it is, and serves the codec's files beside
the crate's root where the module tree looks for them, so the support names nothing but
`std`, and a file of the codec nothing but `std` and its own module tree. Each reaches the
standard library through `__rydshift_extern_core` and `__rydshift_extern_std`, and every other
path written into a crate reaches another crate through a name like them
(`shim/rooted.rs`): `standard_names` declares one at the root of each crate anything is written
into for each crate the written code names. A crate of edition 2015 resolves an import or a path
from the root from its own root, where `core` never is, nor a crate it names only outside an
import, and a bare path reaches an item of the module named like the crate, which a `crate::`
path to a declared name never does. A crate may be `#![no_std]`, so neither leans on the
standard prelude: the crate around them is `#![no_std]` with `extern crate std;` and the two
names, as the island's rustc runs every crate with `--extern std`, and each file imports what it
uses (`Vec`, `Box`, `String`, `format!`, `ToOwned`, `TryFrom`), as a crate of
edition 2015 or 2018 has no `TryFrom` in its prelude, and an array is moved element by element
through `IntoIterator::into_iter`, as its method iterates by reference before 2021. The crate around
them exists to compile and test them, and the fixture probe takes a panic's message the
way the support does. `corpus.txt` is values and the bytes they cross as in each direction,
host to island and then island to host:
the tests of both halves of the codec read it, so a change to the bytes is a change to it.

## `tooling/island_probe/`

A crate with islands written by hand, the support source included
as a module of it the way an injected crate has it. `pixi run build:island-probe` builds
it for `wasm64-wasip1` against the sysroot whose standard library unwinds, which is how an
island is built (`tooling/island-probe.ts`, through `rydshift island-toolchain`). Unwinding must
be asked of the compiler by flag (`-C panic=unwind`): a cargo profile cannot ask for it on a
target whose default is to abort, and a build without it succeeds and aborts on a panic.
