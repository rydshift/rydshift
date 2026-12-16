# Conventions in full

The rules `AGENTS.md` states briefly, with what each one requires in detail.

## Parity is the gold standard

A fixture states behavior by printing it; a
case that must panic is its own `panic_case_*` entry.

## Reject, never approximate

An unsupported construct is an error at the most
precise span available (`Resolver::error`, or `TsCodegen::error` in the TypeScript back
end, which reports through `Diagnostics`); never emit `undefined` or a guess. Only what an
output language physically cannot represent is unsupported, and it stays an error unless the
author chooses the behavior they want with a translation decision (`docs/building.md`), as
`bounds = "unchecked"` takes their word; no default chooses it for them. A construct
that an output language may have no exact form for (raw memory, layout, SIMD, inline
assembly, foreign code) is a `Need`. Which needs a language expresses is the back end's
to say, never the resolver's: classification finds every need before resolution, and
selection sets the item aside, with every item whose body it is written in, since
nothing outside that body can name it. A set-aside item is never resolved, so nothing
else in it is reported. Where the back end has no islands for the build, a set-aside
item is an error, reported once per need per item and worded by the back end (for
TypeScript, by whether the build opted in to islands). A need the back end expresses is
resolved as any construct is; any other met during resolution is a defect of the
classifier and is reported as one.

A raw pointer is two needs. `Need::RawPointer` is a pointer at a whole value, made of a
reference, compared, hashed and written by `{:p}`, which has a form wherever references do.
`Need::PointerMemory` is memory reached through one: arithmetic, reading or writing it, an
integer or a function made a pointer, a cast to another pointee, and the standard library's
functions that do these. An item with both is reported for the second alone.

## Comparisons are Rust's, call for call

A standard function calls a type's comparison
methods in Rust's order and by the method Rust calls (`lt`, `le`, `partial_cmp`, `cmp`), so a
record of `PartialOrd` carries a type's own `lt`, `le`, `gt` and `ge` and one of `Ord` its
own `max`, `min` and `clamp`, and the runtime's `Cmp.lt` and the others call them where they
are. The sorts are ports of Rust's (`mirror/typescript/src/slice/sort/`), which choose how
they compare by the layout of what they sort: its size and whether it is `Copy` and
`Freeze` (`rydshift_ir/src/layout.rs`). A layout also carries the type's name, as rustc writes it, which
`PhantomData`'s `Debug` writes and `type_name` gives in generic code, and whether it has no drop glue, which `mem::needs_drop` reads, so
generic code is handed them the same way. Each call, and each proof of a local impl, names a site of the
crate's `Layouts`; once every body is resolved, `resolve/layouts/` settles what each site
hands on: the layout where the type is known, and otherwise a layout its function or impl is
handed, since a generic item needs the layouts of the types built from its parameters that
its sites demand and its callers, or whoever builds its impl's record, hand them. A crate that
calls a linked one rebuilds what it needs from what that crate wrote (`PortableType`), including
function signatures, anonymous closure and coroutine types, and the principal trait, associated
values and auto traits of a trait object. A
trait's method needs those built from its own type parameters that its default or a local
impl's method sorts by of each call through the trait (`Layouts::requirements`,
`resolve/layouts/requirements.rs`), as a generic function needs its callers to hand them, and
the member that meets it reads them from what the call handed. A call hands what every impl's
method needs, and where an impl's bounds tie a need to its own `Self`, as `C: Consume<u64>`, a
call that selects another impl names a type that does not exist: the call hands it as
`ArgumentLayout::Unread`, the table holds no instance of it, and its lookup fails only where it
is read, which only that impl's members do. A trait other crates may
implement has every call of a method hand the identities of the method's own type parameters,
whatever an impl of another crate's needs. Another crate's calls of its own trait's method hand
none of what a local impl's method needs of the method's own type parameters, as the standard
library's `count` calling a program's `fold`: the method reads those from the frame of the call it
runs under (`ArgumentLayout::Framed`, `Layouts.framed`, `LayoutFrames.framed`). Each call of the
program hands, while it runs, the layouts of the own type parameters of each such method the code
it calls reaches, as rustc's monomorphization lists that code's items to the first of the crate's
own (`resolve/calls/framings.rs`, `Body::framings`); a call in generic code hands, for each, the
type of its own that every instance makes the one it reaches the method at, and a layout that
fails where it is read where none does. A back end that composes layouts
(`LayoutHanding::Composed`, both in the repository) is handed only those of atoms, the
parameters and projections a type holds, and composes the rest of them
(`ArgumentLayout::Composed`, `resolve/layouts/composed.rs`), so a function that calls itself at
ever larger types needs nothing more. An atom no one site knows whole, a projection built of an
impl's parameters and the method's own both, is looked up in the program's table
(`ArgumentLayout::Tabled`): rustc's layout of each instance the program monomorphizes, keyed by
the atom as its item writes it and its parameters' identities, which the record and the call
each hand (`resolve/layouts/records.rs`, `identities.rs`). A type's identity is no function of
its parts': one generic code names is handed whole, and those are errors where nothing hands
them, as are any layouts a destructor needs. A hash map reads the size of its entries only to grow
as std's does, so where nothing can hand it that need is `Unknown`, as is one composed of atoms
where any atom's is, and the map grows as for entries of four bytes or more. The proofs of the
bounds of an associated type generic over parameters of its own, which its impl's record holds,
need what those parameters build as a trait's method needs what its own type parameters build:
the type's declaration requires it, in its generics, of each use of a bound of the type, whose
proof hands it to the record's member of the bound, and the impl's proofs compose it with what
the record holds of the impl's parameters (`layouts/associated.rs`). A part built of both those
parameters and an impl's parameter that no trait argument names, which neither knows whole, and
one another crate's declaration requires of no use, is looked up in the program's table by the
identities of its parameters, which the record and the use each hand of their own: every use of
a bound of an associated type of a trait other crates may implement hands the identity of each of
its own type parameters, and the table holds each instance a use rustc's monomorphization reaches
selects, the projections a monomorphized body names (`layouts/associated_table.rs`).

## Cleanup aborts as Rust's does

Every `finally` the back end writes runs through
`TsCodegen::cleanup`: while a panic passes through it, its drops run through the runtime's
`unwinding`, and one that panics there aborts the process (`SIGABRT`, after
`thread caused non-unwinding panic. aborting.`). A sequence of drops goes on after one that
panics (`TsCodegen::continuing`, the runtime's `dropEach`), the rest run as the panic unwinds.
The runtime's own cleanup does the same through `withCleanup` and `unwinding`. What runs as a
panic unwinds is panicking (the runtime's `panicking`, which is `thread::panicking`, set by
`unwinding` and between `continued` and `continueUnwinding`, never for a dropped future), so a
`Mutex`, or an `RwLock` through its write guard, is poisoned as Rust's is: by a guard given
while no panic unwound that drops as one does. A `PoisonError` and a `TryLockError` hold the
guard, which their drop gives back.

## Std coverage

Is an item in `rydshift_ir/src/std_item/`, parsed from its definition path, what the
back end generates for it in `rydshift_typescript/src/calls/`, and a runtime implementation in
`mirror/typescript` with its own tests. A family whose members all become the same kind
of call is one table (`named_methods!`, `parsed_items!`), not a match arm per member. Every
enum of `std_item/` is `non_exhaustive` to a back end outside the repository, which rejects
an item it does not know at its span; the driver and the back ends in it turn on
`rydshift_ir`'s `exhaustive` feature and match every item, with no wildcard arm.

## Rust

`cargo fmt`, and `cargo clippy --workspace --all-targets --all-features -- -D warnings` must
pass, fixtures included. The compiler, the tooling and the `mirror` crate inherit the
workspace's `[workspace.lints]`: no `unsafe`, no `unwrap`, `expect`, `panic!`, `todo!`,
`unimplemented!` or indexing outside tests (`clippy.toml` allows those in them), no lossy or
sign-changing `as` cast, no `allow` attribute, and no integer arithmetic that does not say how
it overflows: `checked_*` where overflow is a failure, `saturating_*` or `wrapping_*` where that
is what is meant, and iterators where the arithmetic only walked a range. A failure a function
can meet is returned, a test helper's too. The fixtures, whose panics, indexing and `dbg!` are
what they test, and the kernel and island crates, which export through `no_mangle`, keep tables
of their own.
