# Generic code

## Values that are functions

A value of the program's that implements a function trait, handed to generic code that takes it as a
function or given back by it, is turned in place wherever it is held: a field, a shared slot (`Rc`,
`Arc`, a cell, a lock, a once or lazy cell), each collection, a map's entry, an iterator's items, an
enum's variant, a `Result`'s parts, a range's ends, and what an io adapter holds: the reader of a
`Cursor`, `Take`, `Chain` or `BufReader`, each of which reaches it through the bound the call hands,
and the writer or reader of a `BufWriter`, `LineWriter`, `IntoInnerError`, `Bytes`, `Lines` or
`Split`, which keeps the value while the function made of it stands in its place, so what it writes
or reads through still reaches the value (`expressions/program_callables/`, `lang/closure.ts`,
`io/held-values.ts`). Generic code calls it through a record that also answers the value's other
traits (`Closure.heldRecord`), and so does a call of a method of a trait object generic code made of
such a value, whose own bounds' records read the value the function made of it holds.

## Bounds and trait objects

A concrete trait bound is proved where written and occupies no record argument; a bound that
mentions a parameter is handed its selected record. For a possibly unsized parameter, `DynBound`
selects the object-safe record when that parameter is instantiated with `Dyn`, and the full record
otherwise. A parameter known to be `Sized`, or a trait whose generic methods make it unavailable as
a trait object, takes the full record directly, so its generic methods remain callable.

A trait of the crate's declares its record types once, beside it: `TraitRecord`, every record of it,
and where its objects can be made `TraitObjectRecord`, what an object calls through. Each is generic
over `Self`, the trait's type parameters, and a parameter for each associated type of those the
record is written with that the trait does not fix itself, in an order every crate that names it
agrees on (`items/dictionaries/records.rs`). A record handed anywhere names the alias at its bound,
so a record whose generic methods are bounded by other traits of a family, as serde's are, names
each of theirs rather than repeating it, which would multiply with every trait the family holds.

Trait-object vtables carry the records of every runtime supertrait transitively, so a standard trait
such as `Debug` remains directly reachable through multiple user-trait steps, and an `Iterator`
supertrait can be called or upcast to its runtime iterator. The record of `Any` of a trait object
holds the identity of the object's type, which the vtable proof carries last, as `typeId`, and
`typeIdOf`, which gives the identity of the value an object was made of from its vtable: generic
code asks `typeIdOf` of the value where the record has it. The record of an operator of an
operator's object is a method that is never called, as Rust applies no operator to an unsized value,
and so are `report` of a `Termination` object's, `into_iter` of an `IntoIterator` object's, and
`get`, `getMut`, `index` and `indexMut` of a `SliceIndex` object's, each of which takes its receiver
by value; the last carries the glue of what the object reaches where that is an element, as a
position's record does (`calls/records/vtables/never_called.rs`). A supertrait of those traits of an
object of the crate's has no record in its vtable: the record of the object's trait holds that
never-called record by the supertrait's name, as generic code bound by the supertrait is handed, and
an upcast to the supertrait's object keeps only the source vtable's glue.

A vtable's type is written out where the object is named, but for a trait whose vtable would name
an object of the trait again, as one whose method returns `Box<dyn Trait>` does, or one of a trait
whose vtable names it in turn: TypeScript writes a type that holds itself only through a name, so
such a trait declares its objects' vtable as an alias of the trait's own name, generic over the
trait's type parameters and a parameter for each associated type an object fixes, and an object of
it names the alias (`items/dictionaries/named.rs`).

A record holds each supertrait's record by the supertrait's name. Where the trait has one trait as a
supertrait at several arguments, as `From<u8> + From<bool>`, the records after the first are told
apart by their places among the trait's supertraits, and so are those a vtable holds
(`calls/records/supertraits.rs`). A step of a proof names the supertrait it reaches by its trait and
its place (`SupertraitStep`), which selects the member.

The record of `Hasher` of an object calls the object's own methods through its vtable, and Rust's
default over its `write` where the value's impl leaves one out (`hash/forwarding.ts`);
`BuildHasher`'s is the object's own (`hash/build.ts`). Every other trait of the standard library's
has no record of an object, as it is a marker, a callable, or not dyn compatible. An object whose
trait has a function supertrait holds the function it was made of as its data, which a call of it
calls, an upcast to the function's object is, and generic code that takes a function is handed
(`expressions/callable_objects.rs`).

Local impl records are declared after item bodies, in dependency order, so an associated-type bound
record is initialized before a record that embeds it.

A local `Clone`, `PartialEq` or `PartialOrd` record accepts the optional standard-library call site
even when its implementation does not track the caller; a tracking implementation forwards that site
into its function. Callable types accept the two optional locations used by calls through `Fn`
traits; an untracked callable ignores them. Vector `partition` and `unzip` use the runtime's
capacity-aware vector paths, so their resolved `Default` and `Extend` proofs do not become runtime
arguments.

## Layouts

Generic code is handed the layouts it sorts or grows by as `SortLayout` parameters after its bounds'
records (`layouts/`), and a function that meets a trait's method also those each call of the method
hands (`layouts/required.rs`). A record's member of a bound of an associated type generic over
parameters of its own takes, after the records of the bounds the type declares of them, the layouts
and codecs the impl's proofs need of them, which each use of the bound hands
(`items/impl_records/value/extras.rs`, `calls/records/own.rs`). A direct call carries its impl
record's layouts before the selected function's, and passes only the latter to the function itself.
It composes the layout of a type it builds of those of its parts, as rustc lays the type out
(`Layouts`, `slice/sort/compose.ts`, held to rustc's by `pixi run test:layouts`).

Where generic code reads the identity of a type it builds, `Layouts.identified` looks it up in the
program's table, which the crate's std-locations module sets (`TypeId.setComposed`), by rustc's hash
of the type as its item writes it and its atoms' identities; a composed layout no generic code reads
the identity of holds none. A size or offset through `2^53` is a number; a larger one is a bigint,
and composition converts both to bigint for exact arithmetic. Runtime operations that read only
memory layout accept any structural extension of `RustLayout`, so the full `SortLayout` literals
emitted at direct sites retain their comparison metadata.

`size_of`, `align_of`, their `*_val` forms, and `Layout::new` read that same layout. Concrete
queries use rustc's known answer and generic queries read the handed `SortLayout`. A trait object
retains the concrete layout from its unsizing coercion for dynamic `*_val` queries when its erased
value has a concrete sized layout; objects of unsized values leave it absent; `offset_of!` remains
the constant rustc resolves.

A value whose destructor reads layouts stores them under the runtime's destructor symbol where it is
built, beside any records of the destructor's bounds; its drop glue hands both to `drop`. The same
layout carries a reader for `mem::Discriminant`: standard enums and type parameters therefore
produce the discriminant integer whose `Debug`, `PartialEq` and `Hash` records Rust uses, without
depending on the TypeScript representation of a particular enum.

Layout queries include checked array layout construction, retaining `Layout::array`'s `Result` and
exact byte counts past JavaScript's safe integer range.

## Hashers

A hasher of translated code is wrapped when generic code takes it through a `Hasher` bound, or as
the hasher a `BuildHasher` makes, so the runtime can call the translated impl's methods, and is
taken back out when that code returns it or drops it. A `BuildHasher` record keeps `build_hasher`
and an overridden `hash_one` separately: maps use the former, while a direct `hash_one` call uses
the latter. A `ToOwned` record also keeps the `Borrow` record Rust requires of its `Owned`
associated type, so generic code can borrow an owned value through that declared associated bound.
