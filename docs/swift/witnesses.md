# Witnesses and associated types

## Associated types

Each type parameter and associated type of a trait is an associated type of its protocol, retaining
a default the Rust trait gives. A user associated type carries its symbol identity in Swift, and a
colliding trait type parameter is renamed, so Rust names may coincide with generated `Value` and
bound members. Each is also the witness of each bound the trait or an associated type declares that
is no marker (`Bound<index>`, `<Name>Bound<index>`, `witnesses/associated.rs`), which each impl's
witness names from the impl's proofs, so a supertrait a bound hands on is reached through them
(`Witness0.Bound2`), including an `Ord` associated type's `PartialOrd` comparison witness; a value
of an associated type reached through a user supertrait likewise uses that supertrait's bound
witness; a value of an associated type is dropped by its witness's `_drop<Name>`, and an associated
constant is a static function of each witness, evaluated where it is read. A Rust associated type
named `Value` takes a private stable name because the protocol uses `Value` for Rust's `Self`.

## Witnesses

A trait impl is its witness, a caseless enum named for the impl's place among its module's impls
(`impl0`, renumbered where an item of the module has the name) that conforms to the protocol,
generic at the impl's type parameters and the witnesses of its bounds (`items/impls.rs`); a type
parameter named like an associated type takes a private generated name in that witness, leaving the
associated type's protocol name intact. Its methods are named as the protocol names them
(`partialCmp`).

Generic code is handed the witness of each bound on a type parameter or a projection that is no
marker, as a bound on any other type is proved where it is written (`generics.rs`'s `witnessed`): a
type parameter `Witness<index>` that conforms to the bound's protocol, whose `Value` is the bound's
type, and a parameter of its metatype after the function's own, which a call passes the witness its
proof selects (`witnesses/`): the crate's impl's, at the proof's types and nested proofs, or the
runtime's, a generic one at the witnesses its nested proofs select
(`Vec<Swift.Int32>.Debug<Integer<Swift.Int32>.Debug>`). A tuple's are structs over a type pack of
its fields' witnesses (`lang/Tuples.swift`: `TupleDebug`, `TuplePartialOrd`), since a Swift enum
cannot declare one, and an `Option`'s the runtime's `Option<T>`; a vector's `Clone` witness is also
handed its elements' drop glue where a later clone that panics must drop those already made.

The impl of a trait for a type is one, so wherever the trait of a bound names the impl another bound
in scope does, as `Feed` of `trait Feed<I: Iterator>` does beside `I: Iterator`, a `where` clause
makes the two witnesses one type (`Witness3.Bound2 == Witness2`), and where the trait's bound is of a
type the code names, what it gives is written as the type that is. Functions, methods, impls,
protocols and the witnesses of trait objects all take these from `witnesses/shared_impls.rs`. A trait
object's witnesses have one generic for each such impl, however many of its traits name it
(`items/objects/shape/parameter_bounds.rs`).

A trait that comes back to itself, as `trait Dimension: DimMax<Self>` does with `trait DimMax<D:
Dimension>`, is tied to another bound of the item alone: that the impl it names is its own is what
Swift would check by the impl it is checking. A use that hands an impl the program knows beside a
bound in scope that names the same one hands what that bound names, which is all Swift can tell the
two are one by (`tied_witnesses`): `added(dimension, &Ix1::default())` under `D: Dimension` hands
`Witness1.Bound11.Bound2` for `Ix1: Dimension`.

A vector's, array's, or deque's `IndexMut<usize>` witness lends a scalar element through `MutRef`,
while an element represented by a runtime object is lent as that object itself. Vector, array, and
slice range witnesses use the selected `RangeBounds` witness and lend a `MutSlice`; their shared
witnesses return an `ArraySlice`. The `str` and `String` range witnesses similarly preserve their
shared or mutable text view. Hash-map and tree-map witnesses carry the selected borrowed-key
hashing, equality, and ordering proofs. A box's `DerefMut` witness makes the same distinction for
its contents. A mutable reference's `Deref` witness reads its `MutRef`, and its `DerefMut` witness
lends that place. Pins delegate to the pointer they pin; cell and lock guards lend the place they
guard. The witness's `Lent` is what it lends, in the form of the type that is: a bound that fixes its
target to a type whose form is known requires it, and any other leaves it open
(`witnesses/places.rs`). Generic code holds a `&mut` of a parameter or a projection as a `MutRef`, so
what such a bound lends is made one where the call gives it, by the runtime's `GenericPlaces`
(`borrow/GenericPlaces.swift`). An impl of the crate's that lends a `&mut` of a parameter or a
projection lends a `MutRef` too; where the code that names the impl knows the target as a slice or an
object of the runtime's, its witness is wrapped to lend the `MutSlice` or the object
(`witnesses/lending.rs`).

A `SliceIndex` witness (`slice/SliceIndex.swift`) has a `get`, `getMut`, `index` and `indexMut` for
each index of a slice or of text. A position is lent through `MutRef`, or as the object itself when
the element is a runtime object. A range is lent as a `MutSlice` or a `MutRef<Str>`, and a pair of
`Bound`s the same way. Its `Lent` is required and converted as that of `IndexMut` is. Generic code
indexes a slice, a vector or text by a type parameter through the witness
(`calls/indexing/generic.rs`). The `Index` and `IndexMut` it hands on are the runtime's `IndexBy`
and `IndexMutBy` over the witness (`witnesses/slice_index.rs`).

A `ToString` witness is the standard blanket impl at the `Display` proof trait selection necessarily
nests. Repeated bounds naming the same supertrait at the same arguments use the first witness slot,
since Rust coherence makes every route select the same impl; one at other arguments, as `From<u8>`
and `From<bool>`, has a slot of its own (`SupertraitStep`). A `BuildHasher` witness calls its
associated hasher `Hashing`, so Rust's `Hasher` projects as that witness's `Value`, and an equality
fixing it constrains the same type; its declared `Hasher` bound is the `Hashing` witness itself.
Generic code using that projection is handed its drop glue. The `Borrow` bound of `ToOwned::Owned`
is the runtime's `OwnedBorrow` adapter over the same `ToOwned` witness. An impl of `ToOwned` of the
crate's forwards the runtime's cleanup overload to its Rust method, whose translated body already
performs Rust's unwind cleanup, and borrows its owned value through that declared `Borrow` proof,
propagating a panic from the impl. A pin is the value it pins; dereferencing an optional pinned box
reads or lends the box's value. `Option::as_deref` of a cell or lock guard reads the guard's
`value`, while an optional `Arc` reads the shared value.

A tuple of one field uses the witness nested in its `Tuple1` representation for ordering and hashing
too. `Result` orders `Ok` before `Err` and values of one variant by the selected payload witness. A
standard witness is requested only after rustc selects the impl. Witness combinations absent from
Rust, such as `Copy` of `String`, `Ord` of a float, or `Hasher` of an integer, are internal IR
errors rather than unsupported Rust programs.
