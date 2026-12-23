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
socket address as the integers it is made of, `String`, `Vec`, arrays, tuples, `Option`, `Result`,
`ControlFlow`, `Box`, a `Box` of text or of a slice, `Reverse`, `Wrapping`, `Saturating`, the ranges
and `Bound`, every collection of the standard library, `RandomState` (below), `OsString` and `PathBuf`,
`io::Error` and `FromUtf8Error` (below), and a struct or an enum of the crate made of the same,
its codec generic over what the type is, as a linked crate's is (below), and checked at each
instantiation that crosses, holding itself behind a box or in a collection among them: its codec reaches
its own only as a value is written or read. One with a destructor crosses too, and each value
drops once, where its owner drops it: given, the other side's copy is the value; lent, the island
reads a copy it lets go of without running a destructor of the program's, at any depth
(`wire/forget.rs`, `Forget`, `record_forgetting`); and a record the island gives back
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
the crate being analysed by the path of the type's own crate (`records/named.rs`). One only its own crate can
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
(serde_json's `Reference`). One lent is generic over what it is generic over,
requiring of each type a field reads that it can be lent (`RecordParameter::Type`'s `read`), and of
one a marker alone names nothing. One generic over types that declares no lifetime borrows only where a type it is
generic over does (regex-automata's `StartTable<&[u32]>`), so it crosses by the record's one
codec, lent at one instantiation and given back at another.
Every collection crosses as it is laid out, so it is the same collection on the other side and none
of the program's comparisons or hashes runs to make it again. An ordered
collection crosses as the shape of its tree and its entries in order (`wire/ordered.rs`), since
which keys a search compares follows that shape. A hash map or set crosses as its hasher, the size
of an entry, its buckets and its entries: in the order they were inserted where the hasher is
`RandomState`, as both sides keep such a table, and bucket by bucket with the control bytes where
it is any other, whose entries are where their hashes put them (`wire/hashed.rs`). Every island's
standard library is one the driver compiles with tables that can be taken apart and made again that
way (`toolchain/tables/`). A deque crosses as its elements and where in its buffer they begin, a
linked list as its elements, a binary heap as the vector it is in, and a range that ran out as one
that did (`wire/sequences.rs`, `wire/wrapped.rs`). A tuple crosses whatever it holds: the codec is
written for each length over eight that a crate's values hold (`wire/tuples.rs`). An `Rc`, an `Arc` or a `Weak` crosses
as one allocation the program and the island share, by a link either side names it by
(`wire/shared.rs`, `island/shared.ts`, `IslandShared.swift`). Each side keeps a copy of the value,
and the island holds a phantom reference for each strong and weak one the program holds, so the
counts, `get_mut`, `make_mut`, `try_unwrap`, `Weak::upgrade` and the drop are Rust's: the side that
lets go of the last strong reference drops the value, and the other lets go of its copy without a
destructor. The program writes the value once, the first time it writes the link, and a value
changes only through its one strong reference, so a side that holds a strong reference holds the
value as it is, and one that holds none takes the bytes the other hands it over its copy. The
program tells the island of each reference it makes or lets go of, one at a time (`shared_hold`,
`Change`), and a reference it hands over is one of the phantoms, so changes told in any order come
to the same counts: the Swift runtime marks an allocation shared under its link's lock
(`RcCounts`), and the island keeps what the program tells of a link it has not read yet until it
reads it (`Pending`). What a shared reference lends holds its allocations for the call, and the
island holds each as the program's again once it is over (`lending`). The cells and other shared
allocations in the value are parts of the island's copy from then on (`hasParts`): they come back
with the last strong reference, where the program let go of it, or where the program is to change
the value, which parts the allocation from the island first (`sever`).

An `Rc<dyn Trait>` or an `Arc<dyn Trait>` of a `'static` trait object is one allocation too, whose
value is an object of either side's (`wire/objects.rs`, `island/objects.ts`,
`IslandObjects.swift`). For each such trait object the driver writes two functions into the
crate's values module (`adapters/objects.rs`): an island function generic over the object,
which the program generates as the maker of a holder of its objects, and whose proxy is what the
island holds them as; and a function of the program's that makes the object of the island value
the program holds an object of the island's as. Both sides hold the allocation at the trait
object, so a link is read at one type. The program writes its object as an entry of the holder,
for as long as the island holds the allocation; the island reads it into an allocation of its
proxy, which it marks as one of the program's. The island writes an allocation it marked as the
proxy's entry, and any other as an entry of an island value that does not own the object
(`Held::Shown`), whose stand-in the program holds. The side that made the object drops it: the
island lets go of a proxy without dropping the program's object, which the program drops with the
allocation, and lets go of the entry it showed of an object of its own once the allocation is
freed. An object that borrows for a lifetime of its own does not cross this way yet.

A `Cell` or a `RefCell` crosses by value as what it holds and how it is borrowed. Lent, or in a
shared allocation, it is one cell whose value is in the island, under a number (`wire/cells.rs`,
`island/cells.ts`, `IslandCells.swift`): the program's own cell asks the island for each read,
write and borrow (`cell_act`) while it is linked. A `RefCell` hands the program its value for as
long as the program borrows it mutably, and one lent while the program borrows it is borrowed as
often in the island, by guards the program lets go of. Once the loan is over what the cell holds
goes home among the news the host reads after the call (`cell_news`), so what an island changed
before it panicked stays changed. The cells of a call go home together
(`wire/cells/homeward.rs`): each keeps its address until the last has gone, so one that refers to
another writes it by its number, whichever goes first. A reference in a cell refers to a value the island keeps for the
rest of the run, once for each value (`wire/interned.rs`), as nothing says how long the cell holds
it. What changes through one changes in cells, which are lent for the rest of the run: the island
keeps the value once for its cells, and finds it again by them, so both sides reach one cell.
A mutable reference in a cell crosses as the place it refers to (`wire/cells/referred.rs`,
`island/changing.ts`, `IslandChanging.swift`): a number, then what is there. The island keeps what
a place of the program's holds in a box for the rest of the run, and writes it back under its
number, which the program puts in the place: the value moves out of the box as it goes, so an
`Rc` or a `Weak` there counts once, and the next read writes one into the box again. A place of
the island's is numbered by its address and shown, as the island owns what is there, and what the
program writes back under that number goes there. Where the cell moves into the call
the program waits for the place among the news, which the island writes as the call is over, as
Rust's borrow of the place ends with it.

A cell, or a value with cells in it, lent beside a value that holds it is the one that value
holds: the export reads each parameter after every other whose type may hold what it refers to,
and the program writes them in that order (`ReadOrder`, `crossing/order.rs`), so the island finds
it lent already where it reads it.

An atomic of a `bool` or an integer, a `OnceCell`, a `OnceLock`, a `Mutex` and a
`RwLock` are cells the same way (`wire/cells/`, `island/sync-cells.ts`, `IslandSyncCells.swift`).
By value each crosses as its state: a lock as how leaked guards hold it and whether it is poisoned,
then its value. Lent, a number names the same cell to every thread, and the borrows a thread holds
of it, the guards of a lock, are that thread's own. An atomic loads and stores in the island and
does every read-modify-write as a compare-exchange there until one holds. A once cell reads its
value once it is set, as it never changes after, and sets it only where it is empty; a `OnceLock`
the program initializes while a thread of the island's does runs both closures, and keeps the
first value set. The program takes a lock in the island, waiting there for its threads, and has
the value for as long as it holds the lock exclusively, or a copy while it reads it; it puts the
value back as it lets go, which poisons the lock where it was panicking. A lock the program holds
as it lends it holds nothing in the island until the program lets go.

A value the island keeps is in a box an `Arc` or an `Rc` of it is made of where it is, so one the
program shares never moves (`handle::give`, `Held::kept`). So is one whose size only a pointer to it
knows; let go of, it moves into a box of its own, and a weak reference to one the program dropped
before the island saw it is made of the metadata the program wrote after its counts, in an allocation
of the value's layout whose value nothing drops (`held/wide.rs`). One inside another value the program
shares is read into the island's copy as its bits, and its box, its home, is freed as the
allocation's value comes back or is let go of (`wire/homes.rs`). Where nothing changes it through a
shared reference, the bits at home are the same value, which the program goes on reading there. One
that may change has one place at a time, so the program's address leads to where it is from the
moment it is read until it is home again (`Walker::kept`, `homes::moved`): in a shared allocation
until the value comes back, and in what is lent for a call until the call is over. A frame of the
island outside that call may hold a reference into its home meanwhile, which the program's code
reaches only in a call out of the island: for each such call the value is copied home, and back
where it is once the call returns (`homes::Out`), so both places hold what the last one left. An `io::Error`
whose payload the island keeps is read the same way, as the very error it is (`error::copied`).

A shared allocation behind a shared
reference the island gives back or hands a program's method is shown: written as one given is,
the program reads it without holding any of it (`showing`, `lending`), and the island keeps where
its value is, which a reference the program then makes of it is made of while the program holds
no other. An allocation linked to one crate's island crosses to another crate's island where it
is (`shared/foreign.rs`, `IslandSharedElsewhere.swift`): the program asks the first for its
pointer, or, where it moves the reference, for one of the references the first holds for it, and
writes the second the pointer, which counts nothing more. A reference the second gives back is one
of its own links, which the program, asking where it is, finds is one it lent: the second
surrenders it and the first adopts it, so the program holds the one allocation by the first's
link. A cell whose value one crate's island has is lent to another
crate's island where it is: every crate's island is in the program's memory, so the program asks
the first where the cell is and the values it is the first cell of there (`Act::Where`), and
writes the cell to the second as that address (`cells/foreign.rs`, `IslandForeignCells.swift`),
which sends nothing of it home. A parameter may borrow, at any depth: a reference, text, a slice,
`&OsStr`, `&Path`, and any of them inside an option, a tuple, an array, a collection, a box, a
`Cow` or a struct or an enum generic over lifetimes, a linked crate's where this crate can build
it. The host writes what a reference refers to where it meets the reference. The export reads the
value with one holder per parameter (`wire/lend.rs`, `Held`): what each reference refers to is read
into a box the holder has, and the value is made around references to those (`Lent`, whose impl for a
record is written field by field, `lent_codec`). The holder lets go of each box after the call with
no destructor of the program's run. What a value owns beside what it borrows, a `(String, &str)`, is
the function's, which drops it. The holder lives for the call, or as long as what the call gives that
may borrow it (`HeldFor`). What borrows for `'static` has a holder that is never dropped, save text: a
`&'static str` read by the island, a parameter or a field among any value's, is kept for the rest of
the run once for each text it holds, and every later read of the same text borrows the one kept, as is
a `&'static [&'static str]` once for each list of texts (`wire/interned.rs`). Text crosses after a
byte that says whether it is in an allocation the island keeps a copy of, and which and where
(`wire/allocations.rs`), and a slice, a vector or a boxed slice says the same after a bit of its
length (`wire/lend/runs.rs`, `wire/lend/rows.rs`). Both are placed so only for a function
whose code, or the crate's code it calls, reads the address of text, of a run or of an element of
one: makes a raw pointer of it, writes one with `{:p}`, or calls a function that gives a raw pointer
of text it is lent (`IslandExport::lent_text`). A pointer it only reads through, offsets, casts to
another or tests for null says nothing of where the text lies (`classify/scan/observed.rs`), and
another crate's code is not read, as text libraries make raw pointers of the text they search. A
function that may give back some of what it is lent is lent it so too, where the program keeps the
place of it already (`LentText::GivenBack`). The Swift runtime lends each with the array storage it is
in, and the island keeps one copy of each allocation, written again where its bytes changed: what is
lent again, or lent to change, is where it was, a `&str`, a `&'static str` and the borrowed half of a
`Cow` alike, so addresses the island reads of what the program lends compare and subtract as Rust's
do. The elements of a run that own memory or borrow are in slots, one to each the allocation has: a
lend that overlaps another borrows the element that is there, and the last to end takes it out. One
that borrows what its own holder keeps is shared within a thread's calls alone, and a run that may
not share one is a copy of the call's own. Bytes something borrows past the call that lent them, as a
`&'static str`, never change: where the program's differ there, its allocation is gone and another
took its place, which gets a copy of its own. Text or a slice the island gives back from a copy says
where it is, and is the program's own there: in Swift the part of what the call or a call it is
inside lent (`IslandLentText.swift`), in TypeScript a `Ref` into the lent text (`text-wire.ts`) or an
array laid where the lent one's elements lie (`runs.ts`, `layGivenBack`). A TypeScript array is an
allocation, which a mutable view of it is in too; the runtime names each one that is collected
before the next placement it writes, and the island lets go of its copy (`releases.ts`). TypeScript
text has an allocation only in a crate that reads the addresses of text, which holds strings as
objects, and a crate that lends text to a function that reads addresses is one
(`Island::places_lent_text`, `capacity.rs`): a placed `Ref` crosses with its allocation and offset. A
struct or an enum of a crate borrows only where a
field does: one that names a lifetime only in a `PhantomData`, as an island value of a family
generic over a lifetime does, holds nothing borrowed and crosses as bytes, as the marker crosses
as nothing (`holds_borrow`). Nor does a value the island keeps, of a type that names no lifetime,
as clap's `ErrorInner` is beside its boxed `dyn Error` source: it borrows only what lives for the
run, and crosses by its handle. One changed in place, by a `&mut`, keeps
what it borrows where it is only in the island, as a copy read for each call would move it, and an
iterator that measures what it yields by its addresses, as unicode-segmentation's
`GraphemeIndices` does, would answer wrong: its values stay in the island where they can, held by
handles, and keep what they borrow of what was lent. A copy behind a shared reference is let go of after the
call as the holder's boxes are. Given back, a value that borrows is written field by field, each as
what it borrows, for `'static` among it (`Ways`), and so is one that is not generic but holds such a
field at any depth. One a cell holds is read and written whole in the cell, each reference in it as
a cell holds one, also where the same type is lent directly beside it (`Celled`). A `Cow` is which it is, then what it borrows or what `ToOwned` makes of it. A mutable
reference may be a parameter or inside one. What it refers to is written back when the call ends, also
when it ends in a panic, parameter by parameter and in each the last read first, since what borrows
was read after what it borrows (`Held::give_back`). The host reads each into the place that was lent
before the panic goes on (`Island.sendChanging`, `island/changing.ts`, `IslandChanging.swift`). What is
lent to change for `'static` does not cross (`Why::Static`): the function may keep it past the call,
and the program would not see what it changes then. A struct, an enum or a union with a need of its own, declared in
a module, keeps its values in the island. One generic over no type or constant (a lifetime is no
matter), or over types only, each with a default, that no field holds a value of and no destructor
of its own reads, as clap's `Error<F>` names its formatter by a marker alone, lays out and drops
its values alike whatever it is generic over (`instances_alike`), so its exports name it at its
defaults, and a copy of one inside what is lent is read at any of them. A value of any other
records, as the island gives it, how its instance drops and copies it (`handle::give_instanced`),
in the wire of the crate that declares the type (`InstanceRecord`), and the type's one drop
export and one copy export go through that record. Where such a type is `Copy` at some instance it
has a copy export, and the program frees each of its values when nothing reaches it, so a value
of an instance with drop glue that is not `Copy` would be dropped late: it does not cross
(`Why::DroppedUncopied`).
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
without its destructor once the call is over (`RecordCodec::Kept`, `handle::read`): the copy
is never given back, kept for a handle, nor dropped. One that may change through a shared
reference, which is not `Freeze`, changes where it is lent and goes home changed. One that is
`Sync` besides, or of another crate, is refused there: another thread may reach it at home
meanwhile (`Why::Interior`). A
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
how the host hands over what is in them (`Handing`). What a reference given back refers to is
copied to the program with the address of each such value where the island holds it, or where the
program does if it lent the value for the call (`HeldFor::Answer`, `Walker::named`). A value whose size only a pointer to it knows, which ends in a slice, in
text or in a trait object, as winnow's `BStr` does, is held by its address and that pointer's
metadata, the length or the vtable as one of the island's words (`Pointer::Wide`,
`handle::Placed`, `Island.wideHandle`, `IslandWideHandle`); its drop export takes both. The
island reads the metadata with the `ptr_metadata` feature, which every island session turns on;
a sized value's pointer has none, and its handle is its address alone. A handle that comes back
generic over a lifetime, or a reference to one, may borrow what the island keeps, and what the
program lends it shared as bytes, which a value made of them by a cast of its pointer points into, which the export then keeps for as long as the handle lives (`HeldFor::Values`,
`wire/kept.rs`): every export enters a frame, what is kept is shared by the frame and each value
the call gives, a value given back or lent hands what it keeps to the call it goes to, and the
last of them to be dropped frees it, on whichever thread drops it: an `Arc` may be let go of on
another, so what it borrows has to be `Send`. A shown value or slice keeps it until another is
shown where it is. A value lent to change, or that may change through a shared reference, may store what
another parameter borrows for as long as the value's own lifetime, or for longer: it keeps what the
call keeps from the end of the call (`Lend::Storing`, `kept::storing`, `crossing/kept_lent.rs`). A method of an island value of a family generic over lifetimes is an export whose frame
keeps what it keeps in the frame of the call that bound the family's types, whose lifetimes those
are (`island_values::within`, `Frame::kept_in`): an item the program's iterator lends for one, as
`Extend<&'a str>` takes, lives as long as the vector the island extends with it. What the export
is lent to change is kept so too, as the future of an `async fn` that takes a `&mut [u8]` keeps
it: the program writes a number before it, as it does a cell's, and what it holds goes home among
the news of the cells under that number once the last value that keeps it is dropped, which is
when Rust's borrow of it ends, in place of when the call does (`IslandExport::goes_home`,
`kept::keep_going_home`, `Island.goesHome`). What holds an `io::Error` cannot be kept so, and such
a handle is refused where its lifetime is one of those (`BorrowsLent`). A `&mut Formatter`
crosses as its options (`wire/format.rs`, `Island.formatter`): the island formats with a
formatter made from them, which the standard library offers only with the
`formatting_options` feature, so every island session turns it on with `-Zcrate-attr`, and
what it wrote is written back after the call, however the call ends (`Island.formatted`). The impls of traits for
such a type that nothing translated has a value of, and every such type's destructor, are
the island's alone (`select/kept.rs`). What is given back
may borrow at any depth. A mutable reference given back, by itself or inside an option, a result,
a tuple or a collection of the standard library's, refers into what the function was lent to
change, where the function is lent any: the export finds where it refers among the places it
holds for each parameter, by walking them as their cells are walked, and writes that as the
parameter, the place and the path of parts down to it, or the run of elements or bytes of a slice
or text (`wire/located.rs`). The program finds the same place in its own value once what the
island left there is read back, each codec saying where the part at a position of its value is
(`island/placed.ts`, `island/parts.ts`, `IslandLentPlaces.swift`), and changes its value through
it from then on. A box and a `Wrapping` are the value they hold there, and no part of their own. A
mutable reference inside a struct or an enum given back is refused, as is one where nothing is lent
to change. What crosses is decided on rustc's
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
static would be held twice. A constant or a static generic at nothing whose initializer has a
need is no island code at all: rustc evaluates the initializer as the crate is compiled, so the
item is translated as the value rustc gives (`resolve/evaluated.rs`), read off its interpreter
part by part: scalars, text, slices, references to other statics, tuples, arrays, the crate's
structs and enums without a destructor, the standard library's variants, and functions of the crate
made pointers. A value of other parts, a union's bytes among them, leaves the need where it was. A
method of a trait's impl that names a static that holds state is no function translated
code calls, so the type it is an impl for is set aside with it: its values stay in the island,
where the method runs, and translated code holds them by handles. The same is true of a struct
or enum of the crate that a function set aside takes or gives and that keeps it from being an
island function, a value that borrows or holds what does not cross as bytes: a handle holds any
value. So is one translated code builds values of itself that a set-aside function takes or gives
by handle: kept in the island, its constructors run there too. Selection gives each such type as a seed (`Selection::seeds`), and the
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
What is written into the crate never moves a line of it, nor anything along one: an export goes
at the end of a file, on the line of a module's closing brace, or, where code follows that brace
on its line, at the end of another line of the module where only a comment follows
(`Position::After`, `home/place.rs`). What names a function, a method or a type a function's
body declares is written among the items of the block that declares it, where nothing but a
comment follows a statement on its line, inside an anonymous constant: the block's items see each
other, as a module inside the block would not (`Position::Block`, `home/block.rs`). A function of
a module a macro writes is exported from the
nearest module around it with source of its own, when that module can name it. A file that is the
source of several modules declares its exports in each with no export name; each module out to
the nearest whose source is its own hands them on, and that one names them (`Relay`,
`shim/relays.rs`), so each copy's function is reached through its own module. A method of an impl
inside another item, as the `const _` a derive wraps its impl in, is exported from the module
around that item, named through its type and trait as rustc prints them. A `#[track_caller]`
function is called by its export alone on a line the export marks, and a panic located there is
raised in the program at its own call of the function (`Located::Caller`). What is written names no type: an export's held values and
a codec's fields are whatever the function and the type declare, so a private type in a
private module crosses like any other.

In a program that reads addresses, the island writes where each shared reference it lends a closure or
a method of the program's lies before the value (`Handed::Placed`, `wire/lent_where.rs`), and the
program holds the reference at that address (`IslandLentWhere.swift`, `island/lent-where.ts`): of a
value, of a part of one and of a slice's elements. Swift's text lies where its own bytes do, so a
callable an island lends text is refused there in a crate that reads the address of any
(`fail/island_lent_text`), as is a function pointer, which an island calls with copies.

A function pointer crosses as a value of a function trait, by the number the program knows it by
and the address the island does (`proxies/adapters/functions.rs`). The island calls each of the
program's functions through a trampoline of its own, a function of the pointer's signature that
calls the program's function it holds: the island makes as many of a signature as the program
makes functions of it into pointers, which every crate's analysis counts where its code reifies a
function or a closure, at each instance of generic code that does (`classify/trampolines.rs`).
Each manifest keeps its crate's counts, and the island's build writes the trampolines of their
sum into the code that holds them (`shim/trampolines.rs`).

A `const fn` that crosses by an adapter is one const code may call too, which no island runs. It
selects between two functions written beside it, as the standard library's own selecting
functions do (`const_eval_select`): the body it has in the crate, which rustc evaluates for a
constant, and the call of its island function, which the program makes
(`proxies/adapters/constant.rs`). The translated function calls the second. A method of a trait's
impl has nowhere beside it to write them, and one that gives an `impl Trait` would give two
types: the body of either stays as the crate has it, which const code and the island run, and
the translated function calls a function of its module in its place, as for a body a macro
writes.

Where a macro writes the body of a function that crosses by an adapter, nothing can be written in
the body's place: the adapter writes a function of the module beside its island function, which
calls it, and the translated function calls that one with its parameters as they are handed
(`proxies/adapters/runtime.rs`). The body stays as the crate has it, which const code and the
island run, and what it needs is the island function's. An `async fn`'s body is its future, which
the program has to make itself, so one a macro writes is refused.

A struct or an enum of a crate's own that holds what crosses by an adapter, a function pointer, a
trait object or a future, crosses by the adapter as its fields (`convert/records.rs`): a struct's
as a tuple of them, an enum's as a `Result` of its first variant's fields or of the rest, each
converted as it crosses. The side that has the value reads its fields out without dropping it,
and the other makes the value again, so its destructor runs once, where the value ends. Where
the function's module cannot reach a field, the record is taken apart and made by two functions
over its generics and bounds, written in a module of island values inside the deepest module a
field is private to (`Reached::Helped`). One of another crate's whose fields are private or that
it may add to is refused (`CannotCross::RecordUnreached`); one that holds itself has no
conversion of a finite size.
