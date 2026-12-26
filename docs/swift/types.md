# Types, references and slices

## Structs and enums

A struct is a Swift struct, and an enum a Swift enum whose variants' fields are reached through its
accessors (`_Variant_field`, and `_variant` and `_discriminant` of a value, `items/adts.rs`).
Resolved standard types keep every generic argument rustc supplied; a `Pin`, integer wrapper or
`ManuallyDrop` without its value type is therefore an internal IR error.

A type whose fields name projections of its parameters is generic at each (`_Projected<index>`,
`items/projected.rs`), as a drop glue enum is, its `_drop` handed the glue of each; an impl of no
trait extends the type, constrained by same-type requirements where it selects concrete arguments,
and sees each projection as that parameter, equal to its witness's where a bound proves it, and a
trait impl's witness is generic at each its bounds do not prove, and at its glue, which a proof
reads from the type it proves the trait of. An impl of no trait extends its type.

A type that holds a value of its own type where Swift lays it out, as a scope that borrows the one
around it does, holds that behind an object: an enum's case is `indirect`, and a struct stores the
field in the runtime's `Apart` beside a computed property of the field's name
(`items/recursive.rs`).

## References and places

A shared reference is the value it refers to, and a `&mut` of a place the runtime's `MutRef`, which
reads and writes the place through closures that capture its variable (`body/references.rs`).

A `&mut T` parameter whose borrow ends with the call (`Lending::Passed`) is Swift's `inout T`: one
decision per member (`items/inout.rs`'s `member_place`), a trait's requirement deciding for its
default and every impl, so a protocol and its witnesses agree. A body that uses the parameter only
as `*p`, or hands `&mut *p` straight to another `inout`, names the place itself (`body/lending.rs`);
one that captures it in a closure or an async body, keeps it, or borrows a part of it out makes a
`MutRef` over a copy, which a `defer` writes back as the function ends, unwinding included.

A local `let r = &mut place` likewise names `place` directly while every use of `r` is through `*r`
or forwarded immediately to another `inout`; storing, returning or otherwise using the reference
keeps it a `MutRef`; a direct `let ref mut r = place` takes the same place-binding path as a
destructuring pattern. Forwarding a local reference to a runtime object, including one whose
reference layer is already erased in the expression type, hands the class reference itself as the
`inout` place; this includes a trait-object iterator.

`mem::swap`, `replace` and `take` hand such value places to the runtime as Swift `inout`. A slice
hands its mutable view `inout`; a runtime object hands its class reference `inout`, so mutation
still reaches the same object, and a body that names such a parameter through a reference names the
object or the window itself, which is what a `&mut` of one is written as; and a function value or an
existential hands its Swift value `inout`. A `&mut` of a type parameter or a projection is a
`MutRef` whether the call keeps it or not, as what it stands for may be an object. An `inout`
function value is nonescaping, as Swift requires; an ordinary function parameter remains escaping
because Rust may retain it. A user-trait impl takes the requirement's place type when both the
requirement and implementation pass that parameter in place, so associated-type specialization
cannot change the protocol signature.

A caller hands an object or a view from a fresh variable, which nothing rebinds, and an impl of a
trait of the standard library's takes one as it is, as the runtime's protocol does. A trait object's
`&mut self` the call only passes is the place of the value its box or reference holds
(`Receiver::Passed`). Where two arguments of one call are places of one root Swift checks
dynamically, each after the first goes through a temporary written back in a `do { defer }`, so
their accesses do not overlap. A box's `AsMut` and `BorrowMut` witnesses lend a `MutRef` over the
value held by the box, both for a direct call and when generic code is handed the witness. A
mutable-view witness that receives a runtime object is handed `MutRef.of(object)`, a place whose
write is intentionally ignored, because mutation reaches the same object. An impl of a standard
trait takes the object as it is, since its runtime protocol does. A non-settled place is first held
in a mutable variable, since Swift only accepts a variable as an `inout` argument. A mutable runtime
object erased behind `dyn Hasher` or `dyn io::Write` is viewed through a `MutRef`, as those object
protocols require. `Box::write` consumes the uninitialized box representation and makes a box at the
initialized output type; the array intrinsic feeding a vector keeps its array representation. Values
stored by a box or vector retain an owning callable as their representation; only vector methods
that invoke a callback adapt and clean it up.

## Raw pointers

Swift expresses `Need::RawPointer`. Either raw pointer is what a `&mut` of its pointee is, or
`nil`: the `MutRef` of a value Swift holds by value, the object of one of the runtime's, and of
`*const ()` the `AnyObject` it was erased from (`types/written/pointers.rs`). A `&mut` or an object
made a pointer is written as it is; a shared reference to a value is the `MutRef` of the place it
borrows where Swift holds that place in a variable or behind a `&mut`, so the pointer reads what is
written there later, and otherwise `RawPointers.fixed`, whose write is refused as Rust leaves it
undefined (`body/pointers.rs`). Where the function, or a closure in it, assigns a place such a
pointer is made of, or one that holds it, the object stays in the place and takes what is assigned
with `replace(with:)`, and what moves out of the place is an object of its own (`body/storage.rs`,
from the `Storage` the IR keeps of the variable).

A pointer has an address where it points at an object, the object's own (`Unmanaged`), or at a value
an island keeps, the island's address of it, which the value's handle holds: such a type conforms to
`IslandPlaced`. A pointer to a value Swift holds by value is a `MutRef` that keeps where its place
lies (`PlaceAddress`): each variable of a body a pointer or a trait object is made of a place of has
storage of its size, which the body begins with (`RawPointers.storage`), and the place lies in it at
the offset rustc lays it out at, which the driver gives (`PlaceWithin`); one read through a pointer
lies where that pointer's does, one a reference local of the body refers to where the place it was
made of does, and the value of an `Rc` in its allocation (`body/place_addresses.rs`). A pointer
`into_raw` gives so keeps the counts `from_raw` makes the `Rc` of again, and those of one that is an
object of the runtime's are kept in a table by that object (`rc/RcPointers.swift`). A trait object
of the crate's keeps where its value lies the same way (`placed(at:)` of its conformer), and its
vtable, the impl's witness. What an option's `as_ref`, the guard of a `RefCell`, a `Mutex` or an
`RwLock`, a map's entry or a collection's getter lends lies in what holds it, at the offset the
driver gives at the call (`rydshift_ir::body::ElementLayout`, `body/addressed_references/lent.rs`,
`lang/PayloadPlaces.swift`, `lang/LinkedPlaces.swift`), and what a pattern binds by reference at its
offset in what is matched, or at its index in the slice (`rydshift_ir::body::BoundPart`,
`body/addressed_references/bound.rs`). A reference only a call gives, and a guard no local
holds, is evaluated once, for its value and for where that lies (`body/addressed_references/standing.rs`).
What a bound by `Index`, `Deref`, `AsRef` or `Borrow` lends generic code lies where the impl's
witness says: `indexLent`, `derefLent`, `asRefLent` and `borrowLent`, which a program's impl gives
the place of and each of the standard library's overrides (`borrow/PlacedViews.swift`,
`ops/PlacedIndex.swift`, `cell/PlacedLazy.swift`, `borrow/PlacedCow.swift`). The driver puts how a
collection's elements lie on the impl's proof (`ProofNode::elements`), which the back end hands the
witness as a type (`layouts/rows.rs`, `witnesses/placed.rs`), and a call by a bound that reads an
address calls that member (`body/addressed_references/bounded.rs`). A `Cow` whose borrow keeps its
place holds the `MutRef` or the `MutSlice` of it, and takes the impls of what it borrows by that
(`witnesses/cows.rs`); one `From` or `Into` makes of an array borrowed whole lends the array's
elements where they lie (`calls/numbers/converted.rs`, the array's storage `rydshift_ir`'s
`places/ranged.rs`).
A function of the crate that gives a `Cow` of one of its type parameters to a caller whose `Cow`
keeps its place keeps the place too: the crate is generated again with that parameter addressed, so
the function holds the reference it is handed, and its `Cow`, by the `MutRef`, which the caller takes
as its own `Cow` holds it (`calls/functions/kept_cows.rs`). The same holds of an impl of a trait for
every `Cow`, noted where a call hands it a `Cow` that keeps its place, and of generic code that hands
its own `Cow` on to such code: a slice is handed as the window of where it lies (`genericPlace`),
laid out by the row the driver records for a `Cow` of a slice handed to generic code (`cow_row` in
`resolve/calls/element_layouts.rs`), and text as the place it says it lies at. Generic code whose
type parameter a call fixes at a `Cow` that such an impl's witness proves the bound of holds a value
of it as that witness's `Value`: the caller's `Cow` is crossed to the impl's where the call hands it,
and what the code gives back crossed to the caller's (`witnessed_cows.rs`; `witnessed_method_cows` is
for a trait's method generic over its own). A reference to one whose place the code keeps crosses as
that place, which lies where it did (`MutRef.crossed`), and a function that takes or gives one as a
function that takes and gives the impl's (`witnessed_callables.rs`). The standard library's witnesses of other bounds on the
same parameter are written at that `Value` too: the borrow's witness that of the `MutRef` and the
`ToOwned` a `HeldOwning` where the impl keeps the place, and the value's own where it keeps none,
and the glue of a `Cow` handed for the parameter the `CowGlue` of that form
(`witnesses/cow_forms.rs`); its `Deref`, `AsRef` and `Borrow` are `PlacedCow` of the `MutRef`, or
`PlacedCowLentRow` for a slice, where the impl keeps the place, and otherwise the plain `Cow`'s,
the impl noted as one that must (`witnesses/cow_views.rs`). What the code gives back holding such
values inside another type, behind a reference or inside a holder of the standard library's among
them, is recast whole to the caller's (`calls/functions/given_within.rs`). A struct or an enum of
the crate's is made again by a local function of its own, which calls itself where the type holds
itself and moves the fields of one that keeps its destructor out and back without running it
(`forwarded/adts/local.rs`); a pointer, a cell, a lock, a guard or a channel crosses through the
runtime's `crossed` and `placed` of it (`items/recast/held.rs`); a range, an iterator, a `Cursor`
and an io adapter through its `crossed`, a writer in a place through `viewed`
(`items/recast/streams.rs`); a map's entry as the entry of the same bucket or pair of a view of its
map (`items/recast/keyed.rs`, `EntryPlaced.swift`); a thread's key as a view of the key whose every
thread's slot is the original's (`LocalKeyPlaced.swift`). The recaster witness a struct holding a
trait object needs is declared once in the module (`GivenRecasts`). What a call hands generic code
holding such values inside another type is recast whole the other way
(`calls/functions/handed_within.rs`, `recast_handed`): each `Cow` the caller holds of a slice is laid
out in the row the driver measured for that `Cow` (`OperandRow::nested`) and handed as its
`genericPlace`, text at the place it says, and what sits behind a reference crosses as a place both
sides reach, a mutable slice as a view of the caller's elements (`MutSlicePlaced.swift`), whose every
write is made back the caller's. A witness that has no place to give traps where the address is read.
Text lies where the storage of its bytes does (`Str.placedAt`), except text made of bytes whose places
the crate reads: what `from_utf8`, `from_utf8_unchecked`, `from_utf8_lossy` and `utf8_chunks` make of
them is handed the bytes' `MutSlice`, and the storage of the text is kept in a table beside where its
first byte lies, so the text and every piece of it lie where the bytes do (`str/PlacedBytesText.swift`,
`calls/library/placed_bytes.rs`). A path, an `OsStr` and a `CStr` are vectors of their own, so in a
crate that reads where text or a byte lies (generated again with `str` addressed) each view is kept
in a table beside the slice of storage it views: of the text `Path::new` and `OsStr::new` are handed,
of the bytes `from_bytes` and `from_bytes_with_nul` are handed as their `MutSlice`, or of the view a
part, component or ancestor is cut from. The text `to_str` and `to_string_lossy` give of a view is
that slice, which lies where Rust's does (`path/PlacedPathViews.swift`, `calls/placed_views.rs`).
In such a crate an owned conversion that Rust makes by handing a buffer on keeps where it lies: a
vector made of a string's buffer (`into_bytes`, `Vec::from`, `OsString` and `PathBuf::from`) is
given the place its text lay at, and the storage of a string made of a vector's buffer
(`from_utf8`, `from_utf8_unchecked`, `TryFrom`, `into_string` of operating-system text and of a C
string) or handed on to a box (`into_boxed_str` and back) is kept in a table beside the place the
buffer lay at. A C string's bytes, with and without the nul, `from_vec_with_nul` and the C string an
`into_string` error gives back lie where its bytes did (`string/KeptBuffers.swift`,
`calls/library/kept_buffers.rs`). The error of `from_utf8` and of `OsString::into_string`,
`into_os_string`, and boxing a path or operating-system text and unboxing it hand on the vector itself.
`String::from` of boxed text is `into_string`, and boxed text made of borrowed text and a clone of
boxed text copy it into storage of their own, which nothing else shares, as Rust's allocate a buffer
for it (`string/BoxedText.swift`). A string made of borrowed text (`String::from` and `From` handed
to generic code, `to_owned`, `to_string` and that of a `Cow`, `parse`, `format!` of a template with
no arguments, `Cow::into_owned`, a `String` or a `Box<str>` of a `Cow`, and collecting `Cow`s whose
first borrows, into a `String` or an `Option` or a `Result` of one) and a string's clone are copied
into storage of their own, as `Array` of a slice that spans a whole array would share its storage
(`string/OwnedBytes.swift`). A crate that places no text cannot tell the shared storage from a copy,
so there the plain `RustString(_:)`, `Clone`, `Display`, `ToOwned` and conversions share it.
`String::from` of a `String` is the string itself, room and all.
A part a pattern binds behind a reference that is itself a part of what is matched lies in what that
reference refers to. A copy of an item the standard library lends a closure or a function of the
program's made a value, as a copying iterator lends its adapters', is the `RawPointers.fixed(_:at:)`
`MutRef` of storage of its own of the size rustc gives what the parameter refers to, or, of a
generic type, the size the item is handed (`Body::param_referents` and `value_referents`,
`body/addressed_references/copied.rs`, `calls/iterators/owning.rs`), as Rust's lies in a slot of
the adapter's. A pointer made of a place Swift cannot name is refused where it is made when the crate reads the address of a pointer to what it
points at (`addresses.rs`). A trait object made of a reference to a value Swift holds by value, or
of a borrow of a part of what one refers to, addresses what holds that value, so that the next
generation's reference keeps its place (`items/objects/made.rs`). Each pointer type has a kind of the runtime's that says how its
pointers have addresses (`RawPointers.Objects`, `Kept`, `Valued`, `Dynamic`, `Erased` of `*const
()`, and `Unaddressed` of a slice or a string), and one with an address is compared, ordered,
hashed, written by `{:p}` and `Debug`, cast to an integer or to `*const ()`, and exchanged by an
`AtomicPtr`, through `RawPointers.Thin` of its kind, a wide one by its metadata after its address; a
`{:p}` of a reference to one is `RawPointers.Referenced`, `KeptReferenced` or `DynamicReferenced`. A
shared reference to a value Swift holds by value is a copy of it, except where the crate reads the
address of a pointer to its type: the crate is generated again with that type addressed
(`rydshift_ir::places::Addressed`), and a shared reference to it a local, a function's parameter or
its result keeps is the `RawPointers.fixed(_:at:)` `MutRef` of the place it was made of, read as the
value everywhere else and handed on as itself, which `{:p}` writes through `ValuedReferenced`
(`body/addressed_references.rs`). A function of a module or of a type's own impl takes and gives
them so, as the crate that generated it keeps them, and one of a published translation that another
crate reaches takes and gives values; as a value, the function is wrapped to take and give values.
A callable of the program's takes the `MutRef`, which the program and an island hand it; what the
standard library calls with a value takes one of no place (`calls/iterators/owning.rs`,
`generics/handed/valued.rs`). A reference that keeps no place is refused where the address of its
place is read. A pointer to a value an island keeps or to one Swift holds by
value erased to `*const ()` is a `RawPointers.Placement`, the pointer beside its address. A
pointer to a trait object, a slice or text cast to one to a struct that ends in it
(`CoercionKind::Wrapping`, `body/coercions/wrapping.rs`) is a `MutRef` of the struct made around
what it points at, its other fields the zero-sized values the driver hands and each level keeping
its destructor: it reads the struct and writes back the field that holds what it wraps, and lies
where the object does (`RawPointers.wrapped`), where the slice's first element does
(`RawPointers.Elements.wrapped`) or where the text does (`RawPointers.Text.wrapped`). An
`AtomicPtr` is the runtime's `RustAtomicPointer`, under its lock. A read through a pointer carries
the driver's null check: `RawPointers.referenced` and `dereferenced` report the panic and abort as
Rust's non-unwinding one does, and an unchecked read of a null pointer to a zero-sized value reads
one made of nothing, as Rust defines.

## Slices

A shared borrow of a slice is a Swift `ArraySlice` of what it borrows, which counts from where it
begins, so the runtime's `Slices` reads it by position and slices it at a range as Rust's `Index`
checks one (`calls/indexing.rs`); a mutable one is the runtime's `MutSlice`, a window of the vector,
the deque, the boxed slice, the array place or the slice it borrows, which it reads and writes in
place (`slice/MutSlice.swift`, `body/references.rs`); its `Default` is an empty mutable slice, so
`mem::take` rebinds the reference without changing what it viewed. Where the crate reads where a
shared slice or its elements lie, `split_first` and `split_last` give what the written type of
`Option<(&T, &[T])>` holds: the element as the `MutRef` of where it lies in the row the driver lays
out at the call, and the rest as the window of where it lies (`body/addressed_references/placed/ends.rs`,
`slice/MutSliceEnds.swift`).

A sort is handed the slice as the elements it views, sorted by the runtime's `Sorts` by the layout
of what they are (`calls/sorts.rs`); a slice pattern tests its length and reads its elements by
position, its rest a slice of the same kind (`patterns/slices.rs`). A mutable slice of a vector,
array, or boxed slice keeps its owning storage in the runtime's `MutSlice`; writes through a boxed
view are written back to the box (`body/references.rs`, `slice/MutSlice.swift`). A boxed array
unsized to a boxed slice keeps the same elements in an `ArraySlice`, whose box glue drops every
element in order. An array behind any other pointers and cells unsized to a slice keeps each: an
`Rc` or a `Weak` its allocation's counts, a box moves, and a `Cell` or a `RefCell` of the slice is
one whose elements and borrows are those of the cell of the array (`Cell.viewed`, `RefCell.viewed`,
`items/objects/within/`). A `Mutex` or `RwLock` slice view likewise shares the array lock's
monitor, holder and poison state. The remaining direct-slice borrow and non-vector, non-array
mutable-slice branches cannot follow the resolver's accepted borrow and coercion forms and are
internal diagnostics.

A `&mut` of an object that can transfer its complete state is the object itself, as are a pin of
one, a `Context`, and a `dyn Future`, which nothing is assigned to; other runtime objects, including
cells, counted pointers, synchronization objects, atomics and futures, use a `MutRef`, so assignment
replaces the place without changing aliases of its old state. A requirement of a runtime protocol
takes such an object itself and hands the impl's `inout` method a variable of it
(`items/standard.rs`). A `&mut` of a value that is not changed in place is formatted, compared and
hashed by its value's impls, through the runtime's `MutRef`'s witnesses. A slice's `partition_point`
uses Rust's exact binary-search probe sequence. Resolved slice `to_vec`, vector `Extend`, and vector
`drain` calls retain their slice or vector receiver shape after autodereferencing; another receiver
is an internal IR error. Text searches accept every sealed standard-library pattern shape, including
character arrays and slices and shared or mutable borrows of predicates; text indexing lowers
through the indexing path rather than its standard-call fallback. Every formatting impl of a mutable
reference forwards through `MutRef` to the referred value, including integer radix and
floating-point exponent formatting.
