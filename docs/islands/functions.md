# An island function is exactly the function

A set-aside item that cannot be an island function, and whose local callers are all items, is
called by those callers inside the island, and each caller is the export in its place: rustc
instantiates generic code there, so no generic value crosses the boundary, and only what the
caller takes and gives crosses (`select/promote.rs`). A public one of a dependency, a function
or a method of a type's own impl, is reached the same way by each crate that names it: its
library lists it as code only an island runs (`Library::island_only`), and an item of another
crate that names one is set aside with it (`Classification::island_callers`), an export at its
own types in the program's island. So is one that names an item a linked crate could not
translate (`Library::failures`), which the island compiles as it is: regress's `Regex::with_flags`
reaches memchr's searcher, whose vectors of the x86 target nothing translated has, and the crates
above call it from the island. A method of a trait's impl is reached through the trait only
where something calls generic code with a bound that requires the trait of the impl's type at
arguments the impl may have, as `PartialEq<Value>` for `&str` answers no `&str: PartialEq<&str>`
(`classify/bounds.rs`), makes
a trait object of the trait of a value of the type, or, for `main`'s `Termination`, returns one,
or where such a bound or trait object requires it in turn, through the trait's supertraits and
what the impl rustc selects asks, as `io::Error::new`'s `Into<Box<dyn Error>>` requires the
payload's `Error` through the standard library's `From` (`classify/implied.rs`): those reach it,
with what calls it, a blanket impl by any bound on its trait (`Scanned::bounds`).
So a dependency's is code only an island runs like its public functions, and the crates that
reach it call it from their island. A destructor, which every drop reaches, an item a module names
outside any item, and a public item of the package, which the program's own code names
(`Audience`), are still reached only through an export of their own.

A generic function the program's own code calls is an island function where a proxy can stand
for each of its type parameters (`docs/whitepaper/generic-islands.md`): the island compiles it
once, at a proxy that holds a value of the program's by its entry and implements each trait the
parameter's bounds require by calling the program's implementation through the host
(`classify/crossing/proxies/`, `shim/proxies.rs`, `wire/proxy.rs`). The resolver writes, in the
island function's own typing environment, a closure of the program's implementation of each
method the proxies forward, numbered as the shim numbers them (`calls/proxied.rs`,
`Island::proxied`), and the back end hands those with the call. A parameter bound by `Fn`,
`FnMut` or `FnOnce` is a proxy too, whose methods call the program's function value with each
argument of the call's tuple. Where no proxy can stand for a
parameter, the function is set aside with what calls it, as above, and the diagnostic says why.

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
those, 128-bit integers, a `NonZero` as its integer (which the island reads back refusing zero,
`Malformed::Zero`), an `ExitCode` as its status (the byte it was made of, which the island finds by
equality, as the standard library reads it only with an internal feature, and reads back refusing
a status no byte makes, `Malformed::Status`), a `Duration` as its seconds and nanoseconds, an IP or
socket address as the integers it is made of, `String`, `Vec`, arrays, tuples to eight fields, `Option`, `Result`,
`ControlFlow`, `Box`, a `Box` of text or of a slice, `Range`, `BTreeMap` and `BTreeSet`, `HashMap`,
`HashSet` and `RandomState` (below), `OsString` and `PathBuf`,
`io::Error` and `FromUtf8Error` (below), and a struct or an enum of the crate made of the same,
its codec generic over what the type is, as a linked crate's is (below), and checked at each
instantiation that crosses, holding itself behind a box or in a collection among them: its codec reaches
its own only as a value is written or read. One with a destructor crosses too, and each value
drops once, where its owner drops it: given, the other side's copy is the value; lent, the island
reads a copy it lets go of without running a destructor of the program's, at any depth
(`wire/forget.rs`, `Forget`, `record_forgetting`, `Copied`); and a record the island gives back
moves each field out without running its own `Drop` (`record_giving`). Each has written only the half of
its codec the ways it crosses take (`RecordCrossing::Bytes`, `Ways`): one only given back is
written by the island and never read there, and its fields may be anything a function gives back
as bytes, a borrow for `'static` among them; one only lent is read and never written. A linked crate's struct or enum
crosses the same way, generic or not, where this crate can build it: it is public, with every
field public and nothing `#[non_exhaustive]`. Its island half is written into the root of the
crate that writes it, generic over what the type is and requiring what its declaration requires,
and the back ends write theirs where it crosses, at its arguments. It is named as the crate being
analysed names it, a path through the crate that writes it starting at `crate` there (toml writes
toml_datetime's `Datetime`, which evenframe reaches as `toml::value::Datetime`), and one through
the crate being analysed by the path of the type's own crate (`records/named.rs`). A type
parameter in the key of a `BTreeMap` or a `BTreeSet` a field holds, at any depth, is required to be
written where an impl gives a value and ordered where one reads it, and one in the key of a
`HashMap` or a `HashSet` written and hashed and compared for equality, as the collections' own
impls require (`RecordParameter::Type::keyed`, `Keyed`). One only its own crate can
build crosses through that crate's codec, generic or not and borrowing or not, a generic one at
the arguments the crate that hands it over gives: its island half is written into the module that
declares it, in that crate's source, with those of the types its fields hold, and the crate that
hands it to its island writes one that writes and reads it through that crate's
(`RecordCodec::Bridged`, whose crate's `__rydshift_wire` is public for it). Each record is keyed
by the crate that writes it (`RecordKey`, `Writer`) and lists the records its fields reach, which
are written with it. What a crate writes into another travels in its manifest (`Hosted`); the
build merges what every crate writes into one into that crate's manifest, or, for a crate with no
island of its own, into a file of `hosted/` that its session alone reads. One generic over types,
as syn's `Punctuated` is, has the codec written into its crate generic over them, requiring that
crate's codec of each, and the crate that hands it over writes one that requires that codec of the
type as a whole. A type whose fields hold such a one at what it is generic over, as geo_types'
`Geometry` holds a `Polygon`, requires the codec of that, as it does of an associated type of a
parameter a field holds (`Record::through`, `records/through.rs`). A type of the crate that such a
one holds has that crate's codec implemented for it beside its own, through its own
(`Record::relays`). So has a type of a third crate that the crate it is inside does not link,
which Rust's orphan rule refuses any crate: the island's session takes the impls of the codec's
traits without it, and where several crates of the program write one, uses the first
(`island/coherence.rs`). A crate reached only through one that re-exports its types is named to the
island's rustc where its dependencies are searched for (`written.rs`); a private one, or one that borrows, does not cross (`Why::Sealed`). The codec of a
record generic over lifetimes and types names its lifetimes as it declares them
(`RecordParameter::Lifetime`), and one that borrows and is generic over types is given back
(serde_json's `Reference`). What an export holds for a lent one names it at `'static`, which says
how each field is read, and nothing of a type it is generic over says that, so one is lent only
where no field reads a value of such a type, as clap's `Error<F>` names its formatter by a marker
alone, and its bounds name none of its lifetimes. Its codec is generic over those types, bounding
them by nothing of the codec's (`RecordParameter::Type`'s `read`); any other is refused
(`Why::Generic`). One generic over types that declares no lifetime borrows only where a type it is
generic over does (regex-automata's `StartTable<&[u32]>`), so it crosses by the record's one
codec, lent at one instantiation and given back at another. An ordered collection is written in order and built again on
the other side from its keys in that order, so its keys must be ones the standard library
compares, with no code of the program a comparison could run (`Why::ComparedKey`); the island
refuses keys that are out of order. A hash map or set of `RandomState` crosses as its hasher's keys,
its room, its length and its entries in the order it iterates, and from the island the size of an
entry its table grows by, which a small table's room follows; it is built again on the other side
by inserting its entries in that order into one of the same keys and room (`wire/hashed.rs`,
`island/hashed.ts`, `IslandHashed.swift`), so its keys, too, must be ones the standard library
hashes and compares; the island refuses a key that is there twice (`Malformed::Repeated`) and a
room no table of that many entries has. That is the same map because both sides keep such a map's
entries in the order they were inserted, as a translated map of a hasher no program sees keeps
them, and every island's standard library is one the driver compiles to keep them so
(`IslandCrossing`). A map of any other hasher, whose entries are where their hashes put them, does
not cross (`Why::HashedPlaces`). An `Rc` or an `Arc` whose value is `Freeze`, text or a slice
among them, crosses as one allocation the program and the island share, by a link either side
names it by (`wire/shared.rs`, `island/shared.ts`, `IslandShared.swift`). Each side keeps a copy of
the value, and the island holds a phantom reference for each strong and weak one the program
holds, so the counts, `get_mut`, `make_mut`, `try_unwrap`, `Weak::upgrade` and the drop are
Rust's: the side that lets go of the last strong reference drops the value, and the other lets go
of its copy without a destructor. A value changes only through its one strong reference, so a
side that holds a strong reference holds the value as it is, and one that holds none takes the
bytes the other hands it over its copy. The program tells the island of each reference it makes
or lets go of, one at a time (`shared_hold`, `Change`), and a reference it hands over is one of
the phantoms, so changes told in any order come to the same counts: the Swift runtime marks an
allocation shared under its link's lock (`RcCounts`), and the island keeps what the program tells
of a link it has not read yet until it reads it (`Pending`). What a shared reference lends holds
its allocations for the call, and the island holds each as the program's again once it is over
(`lending`). One is refused where its value may change through a shared reference
(`Why::SharedInterior`); where it holds another shared allocation, a value the island keeps or an
`io::Error` (`Why::SharedWithin`); and where it is a slice of elements with a destructor of the
program's, which the copy let go of would run (`Why::SharedDestructor`). One behind a shared
reference the island gives back or hands a program's method is shown: written as one given is,
the program reads it without holding any of it (`showing`, `lending`), and the island keeps where
its value is, which a reference the program then makes of it is made of while the program holds
no other. An allocation is shared with one crate's island, and handing it to
another's is an error at run time. A parameter may borrow: `&T`, `&str`, `&[T]`, `&OsStr`, `&Path`, and those under options
and tuples; the export holds what is borrowed and lends it for the call, so a borrow for
`'static` does not cross as bytes, save text: a `&'static str` read by the island, a parameter or
a field among any value's, is kept for the rest of the run once for each text it holds, and every
later read of the same text borrows the one kept, as is a `&'static [&'static str]` once for each
list of texts (`wire/interned.rs`). So may a struct or an enum generic over lifetimes alone whose
fields are each of those or another such type, a linked crate's where this crate can build it:
the host writes it field by field, and the export holds what each field borrows and builds the
value over it (`RecordCrossing::Borrowing`, `LentFields`). A struct or an enum of a crate borrows only where a
field does: one that names a lifetime only in a `PhantomData`, as an island value of a family
generic over a lifetime does, holds nothing borrowed and crosses as bytes, as the marker crosses
as nothing (`holds_borrow`). Nor does a value the island keeps, of a type that names no lifetime,
as clap's `ErrorInner` is beside its boxed `dyn Error` source: it borrows only what lives for the
run, and crosses by its handle. One changed in place, by a `&mut`, keeps
what it borrows where it is only in the island, as a copy read for each call would move it, and an
iterator that measures what it yields by its addresses, as unicode-segmentation's
`GraphemeIndices` does, would answer wrong: its values stay in the island where they can, held by
handles, and keep what they borrow of what was lent. Its codec names no field's type, so
each field is held as whatever its type holds, which a pattern of the type at `'static` says, and
found again by that type as it is lent. A shared reference to a value that borrows, a
`&&str`, a `&(&str, &[u16])` or a reference to such a struct, is lent as a reference to what the
export lends of the value, which it holds for the call (`Lend::Referenced`). Behind such a
reference a value may own what it holds beside what it borrows, a `&(&str, Limits)`: the export
moves its copy of what is owned into the value it lends (`wire/taken.rs`), and lets that value
go after the call field by field, with no destructor of the program's run (`Forget`), as it does
a copy it reads. Handed by value, what is owned beside a borrow is refused: it would be the
function's to drop and the program's still. A shared slice whose elements borrow, a `&[&str]` or a
`&[(&str, Limits)]`, is lent element by element: the export lends each element as it lends a
parameter, holds the elements for the call, hands the function the slice of them, and lets them
go after the call as it does a referenced value (`Lend::LentElements`, `wire/elements.rs`). Given back, such a type is written field by field, each
as what it borrows, for `'static` among it (`Ways`), and so is one that is not generic but
holds such a field at any depth. A `Cow` given back is which it is, then what it borrows or what
`ToOwned` makes of it; one is never read, as the island has nothing to borrow for it. A parameter may be
`&mut T` or `&mut [T]` itself: crossing as bytes, what it borrows is written back when the
call ends, also when it ends in a panic, and read into the place that was lent before the panic goes on
(`Island.sendChanging`). A struct, an enum or a union with a need of its own keeps its
values in the island when it is generic over no type or constant (a lifetime is no matter), or
over types only, each with a default, that no field holds a value of and no destructor of its own
reads, as clap's `Error<F>` names its formatter by a marker alone (`holds_values`), and declared
in a module. Such a type's values are laid out and dropped alike whatever it is generic over, so
its exports name it at its defaults, and a copy of one inside what is lent is read at any of them.
The generated code holds each by a handle (`Representation::Opaque`,
`Island.handle`), and the island drops it through a drop export when the generated code lets go
of it (`Island.release`), running its destructor there. A value of a `Copy` type is copied in the
island, through a copy export, into a box of its own, so a change through one copy never reaches
another; one lent by value is read where the program keeps holding it (`Access::Copied`). Such a
type has no destructor, so the program frees each copy when nothing reaches it: TypeScript
through a `FinalizationRegistry` (`Island.copiedHandle`, `Island.copyHandle`), Swift in the
`deinit` of what holds the handle (`IslandKept`, `Island.copy`). Swift may let go of that
holder as soon as its handle is read, so a copy and a call that hands such a value hold the
holder until the island has read it (`Island.kept`). A slice of such values that an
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
A type that holds a raw pointer stays in the island once set-aside code reaches its
representation, since what the pointer points at is in the island's memory (`keep_pointing`). A
reference to a struct or enum of the crate whose address the crate's code may read, by making a
raw pointer of one or writing one by `{:p}` (`Scanned::addressed`), crosses by no copy, since a
copy is at another address than the value Rust refers to: the type keeps its values in the island,
and a pointer to one is the island's address of it (`Why::Addressed`).
What reaches them and cannot be set aside or be an island function, such as a generic function
taken as a value, is refused there, and code of a module that reaches them where it is resolved
(`reject_linked_fields`). A value the island keeps that is found inside a value lent behind a shared reference, as syn's
`Expr` is in a `&Punctuated<Expr, Comma>` or a `Cell` in an `Option<&Cell>`, is written as its
handle, and the island reads a copy of the value where it keeps it and lets go of the copy
without its destructor once the call is over (`RecordCodec::Kept`, `handle::copied`): the copy
is never given back, kept for a handle, nor dropped. One that may change through a shared
reference, which is not `Freeze`, is refused there, since the copy would not change with it
(`Why::Interior`). A
handle crosses as `T`, `&T` or `&mut T`, or a shared reference to a `&T` through any number of
them, which the export lends as a borrow of its own (`Lend::HandleReferenced`), borrowed for as
long as the program likes, `'static` among it, since what it reaches is kept by the island until the program lets go of it,
and comes back as `T` or `&T`. It crosses by value inside a container of the standard library too:
an `Option`, a `Result`, a `ControlFlow`, a tuple, a `Vec`, a `Box`, a boxed slice, an array, a
`Range` or the values of a `BTreeMap` or a `HashMap`, any of them inside another. Such a value is
described by its parts (`classification/shape.rs`, `crossing/parts.rs`), which one walk reads for
both ways. Given back, each value the island keeps is moved into a box of its own as the rest is
written (`Given`, `wire/parts.rs`), and one already in a box is handed over in it
(`handle::give_boxed`). Handed to a function, each is moved out of where it is kept as the rest is
read (`Lend::Taken`, `shim/taking.rs`), and the function drops it; one of a `Copy` type is copied
out, since the program still holds its own. Lent to change, the container is read the same way and
what the function leaves of it is written back as new handles, also when it panics
(`Lend::ChangedParts`). A struct or an enum a handle cannot hold, one generic over types or a
linked crate's, holds such values too, at any depth: each is written as its handle by the codec
written beside its type (`RecordCodec::Kept`), so the codec of what holds it moves it into a box of
its own as it is given back (`GivenPart::Held`), and out of where it is kept as it is taken or lent
to change (`TakenPart::Held`). The same codec reads a copy of one lent, so the bytes being read say
whether the host gives up what is in them (`Input::giving_up`). What a reference given back refers
to is copied to the program, which would hold the same value as the island, so no such value may be
in it (`Why::Held`). A value whose size only a pointer to it knows, which ends in a slice, in
text or in a trait object, as winnow's `BStr` does, is held by its address and that pointer's
metadata, the length or the vtable as one of the island's words (`Pointer::Wide`,
`handle::Placed`, `Island.wideHandle`, `IslandWideHandle`); its drop export takes both. The
island reads the metadata with the `ptr_metadata` feature, which every island session turns on;
a sized value's pointer has none, and its handle is its address alone. A handle that comes back
generic over a lifetime, or a reference to one, may borrow what the island keeps, and what the
program lends it shared as bytes, which a value made of them by a cast of its pointer points into, which the export then keeps for as long as the handle lives (`Lend::Kept`,
`wire/kept.rs`): every export enters a frame, what is kept is shared by the frame and each value
the call gives, a value given back or lent hands what it keeps to the call it goes to, and the
last of them to be dropped frees it. A shown value or slice keeps it until another is shown where
it is. A value lent to change, or that may change through a shared reference, may store what
another parameter borrows for as long as the value's own lifetime, or for longer: it keeps what the
call keeps from the end of the call (`Lend::Storing`, `kept::storing`, `crossing/kept_lent.rs`). A method of an island value of a family generic over lifetimes is an export whose frame
keeps what it keeps in the frame of the call that bound the family's types, whose lifetimes those
are (`island_values::within`, `Frame::kept_in`): an item the program's iterator lends for one, as
`Extend<&'a str>` takes, lives as long as the vector the island extends with it. What the export lends to be changed and written back, or what holds an `io::Error`, cannot
be kept so, and such a handle is refused where its lifetime is one of those (`BorrowsLent`). A `&mut Formatter`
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
island function, a value that borrows or holds what does not cross as bytes: a handle holds any
value. Selection gives each such type as a seed (`Selection::seeds`), and the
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
location cannot be an island. A method of an impl inside another item, as the `const _` a
derive wraps its impl in, is exported from the module around that item, named through its
type and trait as rustc prints them. What is written names no type: an export's held values and
a codec's fields are whatever the function and the type declare, so a private type in a
private module crosses like any other.
