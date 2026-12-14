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
mentions a parameter is handed its selected record. The record of an impl of the program's by a
closed proof, one that reads nothing of the code it is made in (no dictionary, handed layout or
codec, type parameter, or proof it is made inside of), is made once where a body makes it: a
constant declared before the statement that first needs it, which every later use in its scope
reads, so the records of proofs that share proofs are as many as the proofs
(`calls/records/shared.rs`). A standard record stays where it is handed, as the parameter it is
handed to gives its factory's type arguments. For a possibly unsized parameter, `DynBound`
selects the object-safe record when that parameter is instantiated with `Dyn`, and the full record
otherwise. A parameter known to be `Sized`, or a trait whose generic methods make it unavailable as
a trait object, takes the full record directly, so its generic methods remain callable.

A trait of the crate's declares its record types once, beside it: `TraitRecord`, every record of it,
and where its objects can be made `TraitObjectRecord`, what an object calls through. Each is generic
over `Self`, the trait's type parameters, and a parameter for each associated type of those the
record is written with that the trait does not fix itself, in an order every crate that names it
agrees on (`items/dictionaries/records.rs`). A record handed at a bound over parameters names the
alias there, so a record whose generic methods are bounded by other traits of a family, as serde's
are, names each of theirs rather than repeating it, which would multiply with every trait the
family holds. An alias over a parameter cannot show a type it stands for in that type's own form,
as a reference to a slice or an iterator's item, so a record at a bound that names a type, or an
associated type the scope does not name, is written out there, naming the records of the traits
already being written out inside it. An associated type of a standard trait that a method's own
bound introduces is a type parameter of the method in every record and object of its trait, unless
an equality of the method's fixes it, even where the scope or the standard library knows it at the
type the record is written at, as an iterator's item: the alias a generic caller instantiates
there names it so (`items/projections.rs`). A method's own parameter that stands for a callable is
written as its signature in the record, as TypeScript relates no two generic signatures one of
whose constraints names another of their parameters; where the method gives a type that names it,
as nom's `map_res` gives `MapRes<Self, G>`, a call through the record states its result as the
program's type, which holds the callable the call handed (`record_output_widened`). A projection
of a type the scope knows, or by a trait argument it knows, is told apart as a projection of that
type: an impl's record of `Self::Output: Mode` projects what the impl fixes `Output` at, and so
does `G: Parser<Self::Output>`.

A record holds the records of the bounds its trait declares on its associated types, whose
projections are those of a projection in turn, and a trait may bound its associated types by
itself, as ndarray's `Dimension` bounds `Smaller` and `Larger`: written as parameters of the
record, they would multiply with every bound followed and never end. Each associated type of a
trait or of one of its supertraits, with a bound it is declared with whose trait has associated
types of its own, is a nested pair of the trait instead (`items/types_objects/`). Beside its record
types the trait declares `TraitTypes`, a member `A0`, `A1`, ... for each projection its records are
generic over and a member `N` of `TraitNested`, which has a member `N0`, `N1`, ... holding the
`Types` of each pair's bound. A record type of a trait with nested pairs is generic over one more
parameter, of its `Nested`, and so is a function, an impl's factory or a method for each bound of
its own of such a trait: a projection reached through nested pairs is a path into that parameter,
`Nested0["N1"]["N"]["N0"]["A0"]`, which TypeScript reads only where a member is named, however
deep. A pair
the trait fixes as `Self` or a projection of it is that type's. Each impl of a trait with nested
pairs declares the interface of what it gives, generic over its type parameters and the `Types` of
each of its bounds, whose nested members are the interfaces of the impls its proofs select, so a
chain of impls that reach one another, as `Ix1`'s `Smaller` is `Ix0`, is a chain of names. A call
hands the nested types of each bound from its proof (`proof_types_object`), and a record type names
them in a member no record holds, `"#nested"`, which a call that leaves its type arguments to
inference infers them from; a record with no factory states its type for that.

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
trait's type parameters and a parameter for each associated type an object fixes, those its
supertraits declare among them, and an object of it names the alias
(`items/dictionaries/named.rs`).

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
record is initialized before a record that embeds it. Records whose impls reach one another, as
`Dimension for IxDyn` holds the records of its `DimAdd` supertraits, whose outputs are `IxDyn`'s
`Dimension` again, have no such order: each a record before it in that order holds is declared
first by the runtime's `unfilled`, which every record and factory holds without reading, and
filled by `fill` where it would be declared (`generation.rs`). For that an impl at no type
parameters of its own writes its supertraits' records into its record from its proofs, rather
than its factory being handed them, and so has no factory; an associated type's bound the impl
proves itself at its own types, as `IxDyn`'s `Smaller` is `IxDyn`, is the record being made, read
by a getter (`items/impl_records/value/extras.rs`). A bound of an impl that names none of its
parameters, as serde's derive writes `Config: Default` for a container with `#[serde(default)]`,
is proved where the impl is written, and its record's factory takes no record for it
(`items/impl_records.rs`). A record that a record it holds refers back to
(`Recurrence::Enclosing`) is made by the runtime's `knot`, which hands the factory the record
before filling it, so the two hold each other (`calls/records/knots.rs`). An impl of `Eq` that writes its own `assert_receiver_is_total_eq` has a
record, which a record of `PartialEq` holds; one that leaves it to Rust's default has none. The
record of `Error` carries `description` and `cause`, deprecated, whose defaults are a text that
says so and `source` (`items/dictionaries/std_records.rs`). A record's factory declares a type
parameter for each associated type of the impl's parameters that its bounds' records or its type
name, in the order the impl alone decides (`factory_projection_keys`). A member that calls a
default method of the trait the impl does not write hands each associated type the method names
as a type argument, at the type the impl gives it (`items/impl_records/defaults.rs`). A trait
impl's constants are reached whole, as its record names every member; a generic impl's are
computed where its record is made, from the impl's parameters and its bounds' records
(`items/constants.rs`).

A call through a record of a method that declares a type parameter for an associated type generic
over types of its own, as nom's `Mode::Output<T>`, writes the method's type arguments out, its own
and then those of the associated types, since TypeScript cannot infer them from what the call
hands; the method's own parameters are renamed apart from those its bound names, as a provided
method of a trait generic over `I` may declare `G` where the impl that inherits it is generic over
a `G` of its own (`record_method_type_arguments`, `items/dictionaries/methods.rs`). A provided
method of the standard library's that takes a function, as `Iterator::for_each`, and is handed a
value of the program's that implements the function trait, calls it as the function made of it
(`expressions/provided/`).

A type is exported from its module whatever Rust's visibility, and a library's private items are
exported from the crate too, as the glue that drops a public type, in the crate or in one that
links it, names the private types it holds, as serde_json's `Error` holds its `ErrorImpl`
(`items/adts.rs`, `naming.rs`). An inherent method is a member of its type's namespace, in the
type's module wherever the impl is written, and a function an impl gives a type, which a proof of
the impl names, is imported by the module that names it from the impl's (`references.rs`). The
registrations module of a crate loads only those of the dependencies the build generates something
of: one reached only for a constant, written where it is read, has none (`host/functions.rs`).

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
the identity of holds none. A call evaluates every layout it hands, those of requirements of impls
it does not select among them, so `Layouts.identified`, `Layouts.tabled` and `Island.tabledCodec`
give an instance the build did not tabulate as one each read of which fails, and the same type at a
call that names it in full is `Layouts.unread` or `Island.unreadCodec`. A size or offset through `2^53` is a number; a larger one is a bigint,
and composition converts both to bigint for exact arithmetic. Runtime operations that read only
memory layout accept any structural extension of `RustLayout`, so the full `SortLayout` literals
emitted at direct sites retain their comparison metadata.

`size_of`, `align_of`, their `*_val` forms, and `Layout::new` read that same layout. Concrete
queries use rustc's known answer and generic queries read the handed `SortLayout`. A trait object
retains the concrete layout from its unsizing coercion for dynamic `*_val` queries when its erased
value has a concrete sized layout; objects of unsized values leave it absent; `offset_of!` remains
the constant rustc resolves. `type_name` and `type_name_of_val` of a type a call names in full are the
constant rustc's intrinsic gives; of a type parameter, the handed layout's `name`.

A value whose destructor reads layouts stores them under the runtime's destructor symbol where it is
built, beside any records of the destructor's bounds; its drop glue hands both to `drop`. The same
layout carries a reader for `mem::Discriminant`: standard enums and type parameters therefore
produce the discriminant integer whose `Debug`, `PartialEq` and `Hash` records Rust uses, without
depending on the TypeScript representation of a particular enum.

Layout queries include checked array layout construction, retaining `Layout::array`'s `Result` and
exact byte counts past JavaScript's safe integer range.

## Lending an iterator or a hasher

Generic code lends an `I: Iterator` or an `H: Hasher` by `&mut` as the object it is, not as a `Ref`,
since nearly every such type is an object. A type that is the name of its own state, an enum of no
data, is not one: the runtime's `lent` and `lentField` give its place instead, typed as the value.
The runtime's own iterator of a record keeps a place for such a value (`held`). The member of an
impl's record that takes one reads the place or the value from what it is handed
(`impl_records/value/lent.rs`), and generic code reads and assigns through such a borrow as through
one of a type parameter it knows nothing of (`deref`, `assignThrough`).

## Lending a function

Generic code that may keep a `&mut F` of a function, in a struct, a vector or what it gives back, is
handed a function that calls what the borrow's place holds and carries the borrow
(`program_callables/borrows.rs`, `Closure.borrowed`); the caller takes the borrow out again. Where
the callee only calls it, it is the function itself.

## Hashers

Code generic by `H: Hasher` is handed the record of `Hasher`, as of any trait, and holds the hasher
as it is. Where that code hashes, the call wraps the hasher and its record as the runtime's
`Hasher`, which calls the impl's methods (`hash/forwarding.ts`, `calls/hashers.rs`); a hasher of the
runtime's is handed on as itself. What a `BuildHasher` makes is the runtime's `Hasher` already, made
by its record, and is taken back out when the code returns it to a caller that names its type. A
`BuildHasher` record keeps `build_hasher` and an overridden `hash_one` separately: maps use the
former, while a direct `hash_one` call uses the latter. A `ToOwned` record also keeps the `Borrow`
record Rust requires of its `Owned` associated type, so generic code can borrow an owned value
through that declared associated bound.
