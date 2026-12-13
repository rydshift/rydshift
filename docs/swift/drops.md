# Drops

## What a type holds

What a projection a type holds gives is dropped by the glue the type is handed for it, whatever
trait the projection is of. `PhantomData`'s `Debug` writes the name of the type it marks, which a
caseless enum of the module gives (`witnesses/names.rs`). When a generic type holds a parameter
bounded by a function trait, its `_drop` sees that parameter as the same runtime `Owning` used by
its methods and drops the closure's captures. An explicit bound by `Drop` hands no separate witness:
the generic value's ordinary drop-glue parameter performs the drop. A standard error whose `source`
is always `None`, including thread-local and channel errors, uses the runtime's `Sourceless` witness
over its standard `Debug` and `Display` witnesses.

## Drop glue

A type's drop glue (`drops/`) is its `_drop` for a struct or an enum (`drops/adts.rs`), its
destructor then its fields, a generic type's handed the drop glue of each type parameter, as generic
code is, which it hands its destructor, and each part's for a tuple, an array or a collection, the
rest running as a panic unwinds once one panics; a type of the standard library's is classed by what
it holds (`drops/standard.rs`).

Standard calls are handed the glue they need at each supported cleanup point: `Cell::set` drops the
old value after installing its replacement, default `Clone::clone_from` installs the clone and then
drops the old target, an unwrap or an expect of a `Result`, handed the drop of the part it gives up
as it panics, `vec![value; n]`, which drops the value where no element takes it and the clones made
so far as a clone panics, a vector's `truncate`, `clear`, `retain`, `dedup` and their kin, `resize`
and `drain`, handed the drop of its elements, which drop what they remove as they remove it, as
Rust's do, an option's `get_or_insert`, which drops an unused fallback before returning the existing
place, a result's `into_iter`, which drops an error before returning an empty iterator, and
`unwrap_or_default`, which keeps its error live while making the default and drops it before
returning, a tuple's clone, which drops the clones it made, last first, as a later one panics
(`calls/clone.rs`), the methods of an iterator that drops its items itself, array `map`, slice
`fill_with`, keyed choices, sorts and selections, and those of a B-tree, a deque or a heap that drop
what it holds, each where Rust's does, and those of a hash map or set that drop what it holds,
handed the runtime's `EntryDrops` of its keys and values (`calls/hash_drops.rs`), which drop them
where hashbrown's do: an insert the key it is given where an equal one is held, and the value then
the key as a hash or a comparison panics; a removal the key it held; an entry the key it is given
where it is occupied, and a vacant one its key as it drops or as its value panics as it is made; a
`clear`, a `retain` and a drain's iterator what they remove, the rest undropped once one panics; a
`reserve`'s rehash in place what a hash that panics leaves unplaced; an `extend`, and a map gathered
from an iterator, the value an equal key held and the iterator once it is done. A hash map's or
set's drop is its state's, then its entries' in the order it iterates, the rest undropped once one
panics, as hashbrown's.

Hash collection constructors and conversions are routed before method lowering; an unrelated
collection operation reaching hash method lowering is an internal IR error. An entry's `Occupied`
and `Vacant` are the entry itself, which a pattern tells apart (`isOccupied`), and their methods the
runtime entry's (`calls/entries.rs`).

## Locals

A local with glue (`body/owned.rs`) owns what follows it in its scope: a `do throws(Panic)` whose
`catch` drops it through the runtime's `Panics.unwinding`, after which it is dropped where the scope
ends, and a `return`, `break` or `continue` drops it before it leaves.

A local that may move out has a flag, read through `Live.holds` so Swift does not warn of a drop a
move left unreachable on one path. A local a part of which moves out on its own has a flag of each
such part with glue, cleared where it moves, and drops what it still holds part by part, of the
variant it is where it is an enum; arrays use rustc's fixed pattern length and preserve its element
cleanup order (`body/parts.rs`); what a pattern binds with glue is owned by the code it guards. A
pattern that takes apart a temporary clears the per-part flags of what it binds, so the temporary's
scope drops only what remains (`patterns/matching.rs`, `patterns/left.rs`).

## The glue generic code is handed

A function of a module or of a type's own impl is handed, after its witnesses, the drop glue of each
type parameter whose values it may drop, as a witness is: a type parameter of the runtime's
`DropGlue` (`DropT: DropGlue`, `DropT.Value == T`) and its metatype (`_ dropT: DropT.Type`), which
its drops call (`DropT.drop(value)`), so it can hand its own glue on to a witness it names; and so
is a destructor, by its type's `_drop`, after the const kinds of the dropped ADT instantiation.

In a trait's default, `Self` drops through the trait's glue enum beside its protocol
(`<Trait>_Glue<Self>`, which calls the witness's `_dropValue`), and a trait type parameter through
its own glue enum, which calls the witness's drop requirement for that associated type; any other
trait's method is handed none, but a crate's `Sum::sum`, `Product::product`,
`FromIterator::from_iter` and `Extend::extend` drop the iterator or the iterable they take through
the witness of its bound (`IteratedGlue`, `IntoIteratedGlue`, `drops/glues.rs::iterated_glues`), and
a parameter of a protocol of Swift's needs none.

It is handed the same for what each bound by `Iterator`, `Future`, `IntoIterator`, `Deref`,
`ToOwned`, `Index`, `BuildHasher`, `Try` or `Residual` of a type parameter gives (`DropItem0`,
`DropOutput1`, `DropOutput1_1` the second a bound gives, `drops/projected/names.rs`), which a call
makes of the type its proof's impl gives, or hands on from its own. A trait's method is handed it
for its own bounds after the glue of its own parameters, as its requirement declares it, a trait's
of the crate's and the runtime's provided methods of the iterator traits alike; an impl's member
that meets a requirement numbered otherwise is handed it by name through its adapter
(`items/impls/adapted/forwarding.rs`). Within a short-circuiting fold an impl writes its own of,
what stops its flow is the fold's result parameter. A concrete `IntoIterator` proof uses
`IntoIteratorGlue<Witness>`, so its selected `IntoIter` type and its glue remain identical.
Projection glue follows user and standard supertrait paths, and a call selects the proof at the end
of the same path. A bound on a user associated type exposes its projections through requirements and
glue enums beside the trait protocol (`drops/projected/associated.rs`). Where the type the bound is
of is known, what it gives is dropped as that type, and where it is an associated type of the
crate's, as what that type's bound fixes it to. A witness holds that glue for its impl's bounds
(`Drop<Name><index>`, `drops/projected/witnesses.rs`), and a trait's default reaches what its bounds
on `Self` and on its type parameters give through an enum beside its protocol that calls the
witness's `_dropBound<index><Name>` (`drops/projected/defaults.rs`). A method's own bound on
what a bound of its trait's parameter gives is handed no such glue, and a value of it that would
drop is an error. A type's glue as a type is
`drop_glue_type` (`drops/glues.rs`): a type parameter's, the runtime's `NoGlue`, or a glue enum of
the module, generic at each type parameter and projection its value names and at the kind of each
constant a value in it is at of the code that names the enum (`drops/glues/constants.rs`).

A `&mut` of an object of the runtime's that is stored remains a `MutRef` whose writes the object
takes in place (`replace(with:)`, `swap(with:)`: a collection, a string, a box, an `Rc`, a cell and
a lock, and `std::mem` of them), as an assignment through one does; one used only for a call is
`inout` like every other passed mutable borrow.

## Temporaries

A temporary with glue is held in an optional declared before the scope it names, whose code is a
`do` that drops those made so far as a panic unwinds; they are dropped in reverse once the scope
ends, and a jump out of it drops those of the scopes it leaves (`body/temporaries.rs`); one a `let`
extends is owned by the `let`'s scope from where it is made, one whose parts move out drops the rest
part by part under per-part live flags, including a lifetime-extended destructuring `let`, and those
of an `if` live through its `then` and are dropped before its `else` (`body/branches.rs`). The
glue-free temporary path is reached only after the caller tests the type and sends every temporary
with glue through that scoped ownership path. A named temporary's IR scope is open while it is
lowered, and a block-extended temporary is lowered while its `let` initializer owns an open scope. A
`super let` local dropped by a named temporary scope uses that scope's optional holder and cleanup,
while one extended to a block is owned by the enclosing block.

## Assignments and destructors

An assignment to a place with glue drops what the place still holds, then writes it, which a
destructor that panics writes too as it unwinds, and the value made for it drops where a panic finds
the place; a local or a part of one that moved out holds its value again once written
(`body/reassigned.rs`). A struct or enum whose `Drop` impl is handed a witness or a layout keeps its
destructor, a closure made where the value is from the proofs and layout site the IR records there,
which calls the impl's witness (`_destructor`, `drops/kept.rs`). A bound by `FromStr`, `TryFrom` or
`TryInto` hands the drop of the error it gives through its witness (`_dropErr`, `_dropError`).
Checked conversions from `char` to `u8`, `u16` and `usize` preserve Rust's `TryFromCharError`, both
directly and through a `TryFrom` witness. A trait's method handed a temporary with glue that the
selected implementation may keep is an error at its span.
