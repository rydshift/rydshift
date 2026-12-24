# The export, and values that cross as bytes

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

What crosses is decided on rustc's
types in `resolve/classify/crossing/` and written as a codec from the IR's types in
`rydshift_typescript/src/island/wire.rs`: a type added to one is added to the other, to the
two halves of the codec and to `corpus.txt`.
