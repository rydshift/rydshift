# Islands

What an island is compiled from, what crosses to it and how.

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
`std`, and a file of the codec nothing but `std` and its own module tree. The crate around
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

## An island function is exactly the function

A set-aside item that cannot be an island function, and whose local callers are all items, is
called by those callers inside the island, and each caller is the export in its place: rustc
instantiates generic code there, so no generic value crosses the boundary, and only what the
caller takes and gives crosses (`select/promote.rs`). A public one of a dependency, a function
or a method of a type's own impl, is reached the same way by each crate that names it: its
library lists it as code only an island runs (`Library::island_only`), and an item of another
crate that names one is set aside with it (`Classification::island_callers`), an export at its
own types in the program's island. A method of a trait's impl is reached through the trait only
where something calls generic code with a bound that requires the trait of the impl's type, makes
a trait object of the trait of a value of the type, or, for `main`'s `Termination`, returns one:
those reach it, with what calls it, a blanket impl by any bound on its trait (`Scanned::bounds`).
So a dependency's is code only an island runs like its public functions, and the crates that
reach it call it from their island. A destructor, which every drop reaches, an item a module names
outside any item, and a public item of the package, which the program's own code names
(`Audience`), are still reached only through an export of their own.

The outermost set-aside item is reached
through an export when it is a function of a module or a method of an impl, not generic,
not `async`, in a module that is source the export can be written into, and takes and
gives values that cross. One value of the machine each way crosses as itself (`bool`,
`char`, integers to 64 bits, floats). Where the island shares the program's memory
(`IslandHost::memory`: the Swift back end's, linked into the program), a `&[T]` or `&mut [T]`
of those but 128-bit integers, and a `&str`, cross as where their elements start and how many
there are, in a function all of whose values cross as themselves: the export borrows the
program's own elements (`shim.rs`), and what it changes is changed in place, also before a
panic. A WebAssembly island has a memory of its own, so a slice crosses to it as bytes, and so
does every value of a function that has any other. Otherwise everything crosses as bytes:
those, 128-bit integers, `String`, `Vec`, arrays, tuples to eight fields, `Option`, `Result`, `Box`,
a `Box` of text or of a slice, `Range`, `BTreeMap` and `BTreeSet`, `OsString` and `PathBuf`, and a struct or an enum of the crate that is not generic, has no
destructor and is made of the same, holding itself behind a box or in a collection among them:
its codec reaches its own only as a value is written or read. Each has written only the half of
its codec the ways it crosses take (`RecordCrossing::Bytes`, `Ways`): one only given back is
written by the island and never read there, and its fields may be anything a function gives back
as bytes, a borrow for `'static` among them; one only lent is read and never written. A linked crate's struct or enum
crosses the same way, generic or not, where this crate can build it: it is public, with every
field public and nothing `#[non_exhaustive]`. Its island half is written into the root of the
crate that writes it, generic over what the type is and requiring what its declaration requires,
and the back ends write theirs where it crosses, at its arguments. One only its own crate can
build crosses through that crate's codec: its island half is written into the module that
declares it, in that crate's source, with those of the types its fields hold, and the crate that
hands it to its island writes one that writes and reads it through that crate's
(`RecordCodec::Bridged`, whose crate's `__rydshift_wire` is public for it). Each record is keyed
by the crate that writes it (`RecordKey`, `Writer`) and lists the records its fields reach, which
are written with it. What a crate writes into another travels in its manifest (`Hosted`); the
build merges what every crate writes into one into that crate's manifest, or, for a crate with no
island of its own, into a file of `hosted/` that its session alone reads. A generic one, or one
that borrows, does not cross (`Why::Sealed`). An ordered collection is written in order and built again on
the other side from its keys in that order, so its keys must be ones the standard library
compares, with no code of the program a comparison could run (`Why::ComparedKey`); the island
refuses keys that are out of order. A parameter may borrow: `&T`, `&str`, `&[T]`, `&OsStr`, `&Path`, and those under options
and tuples; the export holds what is borrowed and lends it for the call, so a borrow for
`'static` does not cross as bytes. So may a struct or an enum generic over lifetimes alone whose
fields are each of those or another such type, a linked crate's where this crate can build it:
the host writes it field by field, and the export holds what each field borrows and builds the
value over it (`RecordCrossing::Borrowing`, `LentFields`). Its codec names no field's type, so
each field is held as whatever its type holds, which a pattern of the type at `'static` says, and
found again by that type as it is lent. Given back, such a type is written field by field, each
as what it borrows, for `'static` among it (`Ways`), and so is one that is not generic but
holds such a field at any depth. A `Cow` given back is which it is, then what it borrows or what
`ToOwned` makes of it; one is never read, as the island has nothing to borrow for it. A parameter may be
`&mut T` or `&mut [T]` itself: crossing as bytes, what it borrows is written back when the
call ends, also when it ends in a panic, and read into the place that was lent before the panic goes on
(`Island.sendChanging`). A struct, an enum or a union with a need of its own keeps its
values in the island when it is generic over no type or constant (a lifetime is no matter) and
declared in a module: the generated code holds each by a handle (`Representation::Opaque`,
`Island.handle`), and the island drops it through a drop export when the generated code lets go
of it (`Island.release`), running its destructor there. A value of a `Copy` type is copied in the
island, through a copy export, into a box of its own, so a change through one copy never reaches
another; one lent by value is read where the program keeps holding it (`Access::Copied`). Such a
type has no destructor, so the program frees each copy when nothing reaches it: TypeScript
through a `FinalizationRegistry` (`Island.copiedHandle`, `Island.copyHandle`), Swift in the
`deinit` of what holds the handle (`IslandKept`, `Island.copy`). A slice of such values that an
island function is lent or gives back is where the island keeps them, and crosses as where its
elements are and how many (`Lend::Elements`, `Given::ShownElements`, `Island.handleElements`):
a row translated code holds is its own and is no such slice, so what calls the function is set
aside to call it in the island with the row it holds (`row_callers`), while code that keeps such
values in a row, moves them and lends each alone stays translated. This remains true when
translated code in another crate holds the value: the declaring dependency's manifest hosts the
drop and copy exports, and the program's one island includes that manifest. A dependency's public struct
or enum that holds such a value in its fields, at any depth, keeps its values in the island too
(`holding_types`), so a crate that links it lends one to its island where the island reaches
what it holds. A value of such a type that an item which cannot be an island function itself
builds of fields alone, each crossing whole, is built in the island by a constructor of its
variant: an island function that takes the fields in the order they are written, which is the
order Rust evaluates them in, and gives the value's handle (`classify/built.rs`,
`Classification::constructors`). The item stays translated and calls it, so generic code builds
such a value without running in the island. Within the declaring crate, whatever reads or builds its fields or tells
its variants apart is set aside with it (`representations`), and so is such code of a crate that
links it, which reaches only the fields Rust lets it: the program's one island compiles each
crate's set-aside code beside the crates it links, and a handle is an address any of them reads.
What reaches them and cannot be set aside or be an island function, such as a generic function
taken as a value, is refused there, and code of a module that reaches them where it is resolved
(`reject_linked_fields`). A
handle crosses as `T`, `&T` or `&mut T`, borrowed for as long as the program likes, `'static`
among it, since what it reaches is kept by the island until the program lets go of it,
and comes back as `T`, `&T`, or inside an `Option`, a `Result`, a tuple, a `Vec`, a `Box` or an
array, any of them inside another, each value the island keeps moved into a box of its own as the
rest is written (`Given`, `give_vec`). A handle that comes back
generic over a lifetime may borrow what the island keeps, and is refused where that lifetime is
also one of a parameter lent as bytes, which the export holds for the call alone (`BorrowsLent`). A `&mut Formatter`
crosses as its options (`wire/format.rs`, `Island.formatter`): the island formats with a
formatter made from them, which the standard library offers only with the
`formatting_options` feature, so every island session turns it on with `-Zcrate-attr`, and
what it wrote is written back after the call, however the call ends (`Island.formatted`). The impls of traits for
such a type that nothing translated has a value of, and every such type's destructor, are
the island's alone (`select/kept.rs`). What is given back
may borrow at any depth, and not mutably. What crosses is decided on rustc's
types in `resolve/classify/crossing/` and written as a codec from the IR's types in
`rydshift_typescript/src/island/wire.rs`: a type added to one is added to the other, to the
two halves of the codec and to `corpus.txt`. Anything else is
an error that names the item and the reason (`CannotCross`), unless nothing translated
can reach the item: a private function, method of a type's own impl, constant or static
that only set-aside items name is compiled into the island with them and needs no export
(`Reach`), and so is any item, set aside or not, that only set-aside items name: code only
an island uses is never translated. A static that holds state (`mut`, thread-local, the key of a
`thread_local!`, or not `Freeze`) is one value of the program: once island code reaches one, the
island holds it, and every item that names it is set aside with it (`select/shared.rs`); one of
those that translated code reaches and that cannot be an island function is an error, since the
static would be held twice. A method of a trait's impl that names one is no function translated
code calls, so the type it is an impl for is set aside with it: its values stay in the island,
where the method runs, and translated code holds them by handles. The same is true of a struct
or enum of the crate that a function set aside takes or gives and that keeps it from being an
island function, a value that has a destructor, borrows or holds what does not cross as bytes: a
handle holds any value. Selection gives each such type as a seed (`Selection::seeds`), and the
crate is classified again with it seeded, since what crosses is decided by the types whose
values stay in the island, until a selection seeds nothing. A thread drops its
`thread_local!` values in one list, the last made first, so once the island holds one whose value
has a destructor it holds every such key of the crate, and what names them runs there too. A
set-aside item is never silently absent otherwise. An island's pointers are as wide as those the
crate was analysed with, so `usize` and `isize` cross as the 64-bit values they are, and what the
island computes of a pointer's width, a zero-sized vector's capacity among it, is what the
program would; a back end whose island's pointers are narrower refuses an island function that
takes or gives one. A layout query whose answer in the island
is not the answer of the analysis stops the island's build at the query: both sessions
gather what each query learns (`resolve/classify/layout.rs`) and the island's compares.
What is written into the crate never moves a line of it: an export goes at the end of a
file, or on the line of a module's closing brace, and a function that reads its caller's
location cannot be an island. What is written names no type: an export's held values and
a codec's fields are whatever the function and the type declare, so a private type in a
private module crosses like any other.
