# The standard library's traits

## Formatting and text

Formatting arguments and panic locations carry their standard copy, clone and formatting witnesses;
a waker its clone, which shares its data, and its `Debug`, which writes the addresses of its data
and vtable as `fmt::Pointer` does (`Formatter.pointer`), and a context its `Debug`. Mutable text
writes in-place ASCII case conversions back through its `MutRef`. Standard iterable witnesses retain
drop glue for unconsumed option and deque elements, and standard sums and products compose through
options, results, integer wrappers and durations.

## The witnesses of the standard library's traits

A trait is a protocol whose `Value` is its `Self` and whose methods are static requirements taking
the receiver first: the crate's own (`items/traits.rs`, its default methods an extension of the
protocol, in which the witness of the trait's own bound is `Self`, and which drops a value of `Self`
through the witness's `_dropValue`, a requirement of every trait with a default, which a trait
object's witness meets too), and the standard library's the runtime's (`DebugWitness`,
`PartialOrdWitness`, and an operator's `AddWitness`, of what it takes on its right and gives,
`ops/Operators.swift`, a borrowed hash or tree set's bitwise and subtraction witnesses clone the
corresponding lazy set operation into the owned set Rust returns (`collections/SetOperators.swift`),
a `Cow<str>`'s `+` and `+=` of text or of another `Cow<str>` append as Rust's do, an empty left side
becoming the right side and a borrow first made a string with room for both
(`ops/CowOperators.swift`), a crate's `fmt::Write` its `FmtWriteWitness`, whose provided methods are
Rust's defaults and whose formatter sink dispatches each string and character write through the
impl, a compound assignment's the `AddAssigning` of its operator; a conversion's `FromWitness`,
`IntoWitness` and `FromStrWitness`, `convert/`, with standard parsing witnesses for integers,
floats, `bool`, `char`, `String` and nonzero integers, and owned conversion witnesses for strings,
byte vectors, boxes, boxed slices, options, a `Vec` of a deque or a heap, an `io::Error` of its kind
and an `ExitCode` of a byte; the compiler's own `Copy` of a closure, a function or `!` the runtime's
`Copied`; a view's `AsRefWitness`, `BorrowWitness` and `DerefWitness`, `borrow/Views.swift`; and
`IntoIteratorWitness`, `FromIteratorWitness`, `SumWitness` and their kin, `iter/Iterables.swift` and
`iter/Accumulations.swift`, each chosen in `witnesses/conversions.rs`); an impl's method that takes
a place `inout` meets the runtime's requirement through a member that forwards to it, handed a
`MutRef`'s place, or a copy of the object or window a `&mut` of a runtime object or a slice is
(`items/standard.rs`).

A trait object's impl always reaches its vtable witness path, including its formatting supertraits;
a standard `ToString` witness carries the `Display` proof its blanket impl requires. Likewise, a
resolved standard `FromStr` call has one of the back end's mapped standard outputs, while a resolved
slice method has a slice receiver after rustc's autodereferencing; the absence of any of these facts
is an internal IR error. `Error` of a box or an `Arc` forwards through the pointed error's witness,
including an `Arc<dyn Error>`.

Calls written directly as `Index::index`, `IndexMut::index_mut`, `DerefMut::deref_mut`, or one of
the view traits' methods enter that same trait-call lowering: bounded and crate-defined impls
dispatch through their witnesses, while standard impls use their ordinary indexing, dereferencing,
and view paths. A box's `DerefMut` witness lends a `MutRef` to a value Swift holds in a place and
lends an object directly when its value changes in place. Compound-assignment trait calls always
receive rustc's mutable borrow of their receiver; any other IR shape is an internal error.

A crate-defined or bounded `FromIterator` call dispatches through that witness before
collection-specific gathering; standard collections use their exhaustive runtime gathering paths.
Boxed text and slices, heaps, cows of slices, String from boxed text, and tuples gathered through
`Default` and `Extend` have records in `iter/Accumulations.swift` and `iter/Gatherings.swift`.
`partition` and `unzip` likewise make crate-defined output collections through their selected
`Default` witnesses and add each item through the matching `Extend` witness, retaining cleanup for
both partially built outputs.

`CloneWitness` dispatches both `clone` and `clone_from`, so a bound calls an impl's override while
its protocol extension performs Rust's default replacement; the witness of an impl of the crate's
that writes no `clone_from`, of a type with glue, meets it itself, dropping the old value after the
clone takes its place (`items/standard.rs`), as a collection's `clone_from` calls it element by
element. Its `MutRef` overload copies the target into an `inout` temporary and writes it back with
`defer`, preserving changes made before a panic. Runtime objects use a `MutRef` setter that
transfers replacement state into the borrowed identity, and writes nothing back where the object
changed in place is what is written.

Runtime deques, heaps, and reference cells override `cloneFrom` to preserve their allocation or
dispatch to the value they hold, matching their standard-library impls. Each panicking `RefCell`
operation receives the location of its own call before closure cleanup wraps that call. A located
bounds check or other operation in one of its operands consumes only that operand's location and
cannot hide the outer cell call's. Collection resolution sends only actual `VecDeque` methods and
constructors to deque lowering; another collection operation there is an internal IR error.
`BTreeSet::get_or_insert_with` searches with the selected `Borrow` and `Ord` witnesses, calls its
producer only for a vacant edge, and validates and drops the produced key at Rust's library
comparison location before inserting it. Before printing, bindings no generated code reads are
written to `_`, preserving evaluation of their initializers without producing Swift unused-binding
warnings.

Binary-heap clone witnesses carry the element drop glue, so a clone panic drops every element
already cloned. Tree default witnesses likewise carry their keys' and values' drop glue into the
empty tree they make. Hash-builder states provide their standard-library `Debug` output. Array
default witnesses carry their fixed length and element drop glue, making each value in order and
dropping those already made when a later default panics. Defaults of weak pointers, binary heaps,
atomics, pinned pointers, manually dropped values, and process exit codes use their standard
representations and selected nested witnesses. `[T; 0]` and a box or an `Rc` of a `str` or a slice
default to empty values, asking no `Default` of what they hold, as their impls bound none. A slice
iterator, mutable slice iterator, vector owning iterator, or `Empty` defaults to the runtime's empty
element source; a collection's other iterators to what the collection makes of nothing, and `Chain`,
`Rev`, `Fuse`, `Enumerate`, `Copied`, `Cloned` and `Flatten` of standard iterators to the adapter of
their defaults, a fuse keeping a `FusedIterator` (`witnesses/iterator_defaults.rs`,
`iter/IterDefaults.swift`); one of the crate's iterators an adapter holds is stepped through an impl
`Default` is not handed, and is refused. A box of an `OsStr` defaults to an empty one. Mutable
slices and strings default to their empty views.

`Deref` of a cell's or a lock's guard and of a heap's `PeekMut` reads what it lends, and of a
`ManuallyDrop` is the value Swift holds it as. `Deref` of a `&mut` reads what its place holds
(`BorrowedThrough`); a `&mut [T]` is viewed as its elements and lent again as the window it is
(`MutSlice.Shared`, `MutSlice.Lent`), and a box lends the place of what it holds, a window of a
boxed slice (`borrow/MutViews.swift`). `Vec::into_boxed_slice` boxes a slice of the vector's current
elements, preserving that mutable window for the boxed slice's `AsMut` witness. A view witness
handed to generic code follows the bound's declaration-form argument: an object target declared as
`U` is lent through `MutRef<U>`, including through a user-trait requirement, and a concrete mutable
slice crosses a generic `&mut U` through a write-through `ArraySlice` place. A projection equality
fixing a returned mutable borrow to a slice selects the same `MutSlice` representation as a directly
named slice.

`IntoIterator` of a shared borrow of a vector, an array, a slice, an option, a deque, a heap, a tree
or a hash table is the iterator its `iter` makes (`iter/SharedIterables.swift`); mutable borrows use
their write-through iterator, and results and boxed slices have owned and borrowed forms
(`iter/MutableIterables.swift`, `iter/IterableCollections.swift`). `Extend` witnesses of deques,
heaps, trees, hash tables (with the glue of a key or value they drop), text (by `char`, `str`,
`String`, `Box<str>` or `Cow<str>`) and `()` take the iterator `into_iter` makes and drop it once
done (`iter/CollectionExtends.swift`); one of borrows of `Copy` elements is the elements' witness. A
tuple's variadic `Extend` witness distributes every item tuple to the corresponding field witness
(`lang/Tuples.swift`).

The derives of a channel's send errors, of `AccessError` and of an atomic `Ordering` are the
runtime's, the send errors' over the witness of what they hold. A deque's, a heap's, a tree set's
and a hash set's borrowing iterator and a tree set's range clone by lending the same elements again
at the same position, and a heap's `IntoIter` as its vector's, cloning each element it has left.

Primitive witness lowering receives only the traits rustc selected for `bool`, `char`, `str`, or
unit. An ordering, formatting, or `Hasher` witness outside those types' actual impls is therefore an
internal IR error rather than a translatable Rust program. `Cell` and `RefCell` ordering witnesses
forward every comparison to the held value, copying a `Cell`'s value and borrowing a `RefCell`'s
value as Rust does. Hash-table `FromIterator` witnesses carry the state drop glue, so making the
iterator or filling the table drops a custom hasher state if construction panics. Tuple `Clone`
witnesses carry the glue of every field before the last, so a later field's clone panic drops each
clone already made in reverse order. Calls of a crate or bound's `fmt::Write` impl use
`FmtWriteWitness`; the intrinsic formatting write path consequently receives only the runtime
formatter and string representations.

Debug builders own the iterator handed to `entries`, dropping each entry after it is formatted and
dropping the iterator on normal completion or panic. Text joining receives `&str`; accepted string,
box and crate-defined dereference coercions are therefore already text by the time Swift call
lowering sees the separator. Joining vectors, arrays and slices hands the runtime the elements' drop
glue, so a clone panic drops every clone already placed in the output vector. Generic and
crate-defined parts use their selected `Borrow<str>` or `Borrow<[T]>` witness before joining or
concatenation; Rust's sealed slice traits guarantee one of those borrowed shapes and the matching
separator. A slice binary search by key drops each key made by its closure immediately after that
comparison, including while a comparison panic unwinds. Slice `fill` calls an element's `clone_from`
for every position but the last, then moves the supplied value into the last position, including
cleanup of an unused value and replaced values. Mutable slice `get` ranges keep writing through the
original slice, and `clone_from_slice` calls the selected `clone_from` in order after checking the
lengths.

`Cow<str>` uses the string representation, while slices select `OwnedSlice` and every other standard
`ToOwned` impl selects `OwnedClone`. A crate-defined `ToOwned` impl is its generated witness: its
`to_owned` method makes `Owned`, and its `borrow` requirement forwards through the selected
`Borrow<Self>` impl of `Owned`. Resolved `Cow` calls therefore carry the exact owning witness for
either a standard or crate-defined implementation.

## `Cow`

A `Cow`, of `str` as of anything else, is the runtime's enum of what it borrows and what owns one,
which it borrows through the `ToOwned` witness (`Str.ToOwned` for text); a `Cow` of `str` compares
with text of another type through `CowText` (`borrow/Cow.swift`).
