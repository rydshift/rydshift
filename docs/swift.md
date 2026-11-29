# The Swift back end

Apple bindings convert Rust `char` to Swift `Character`; a value coming back must contain one
Unicode scalar.

What generated Swift looks like, and how each construct of Rust is lowered. The runtime it stands on is `docs/swift-runtime.md`.

## `rydshift_swift/`

The Swift back end, and its plugin, `rydshift-swift` (`main.rs`). The
only code that knows what generated Swift looks like or what `RydshiftMirror` declares
(`runtime.rs`). `swift/` is its syntax tree and printer; `body/` lowers a function's body,
each expression as a value or into where its value goes (`Dest`), Rust's expression blocks,
`if`s, `match`es and loops becoming Swift statements, and what an expression statement declares
a `do` of its own, as its temporaries end with it (Swift type-checks a scope of many locals in
quadratic time); `calls/` generates std calls by family.
Rust's `crate::a::b` is Swift's `crate.a.b`: each module is a caseless enum its file declares
in its parent, so nested modules' files are named by their path joined with dots, since a
Swift module rejects two files of one name, and each module above one generated is generated,
empty where nothing of it is reached; an item of a module whose name an earlier one of it has,
as two declared in the bodies of different functions may, takes the first numbered form of its
name none of the module's has (`index.rs`). Each crate is a Swift module of its own: a
dependency's files are under `deps/<directory>/`, its module named for the directory
(`paths.rs`), and a file imports the module of each crate it names (`index.rs`); the conformance
check compiles each dependency before the library, each after those it imports
(`conformance/dependencies.rs`). A library packaged with `rydshift package` is a SwiftPM package
(`package.rs`: a `Package.swift` of one static library, on the runtime's package by its registry
identity, `rydshift.mirror`, and the runtime's platforms), whose module is named for its registry
name (`Rydshift_<name>`, `paths.rs`'s `package_module`), which code importing a published crate
imports, and which the check compiles from each `--package` it is handed. A struct is a Swift struct, and an enum a Swift enum whose
variants' fields are reached through its accessors (`_Variant_field`, and
`_variant` and `_discriminant` of a value, `items/adts.rs`). Resolved standard types keep every
generic argument rustc supplied; a `Pin`, integer wrapper or `ManuallyDrop` without its value
type is therefore an internal IR error. A type whose fields name projections
of its parameters is generic at each (`_Projected<index>`, `items/projected.rs`), as a drop glue
enum is, its `_drop` handed the glue of each; an impl of no trait extends the type, constrained
by same-type requirements where it selects concrete arguments, and sees each projection as that parameter,
equal to its witness's where a bound proves it, and a trait impl's witness is generic at each
its bounds do not prove, and at its glue, which a proof reads from the type it proves the trait
of. An impl of no trait extends its
type. Formatting arguments and panic locations carry their standard copy, clone and formatting
witnesses; a waker its clone, which shares its data, and its `Debug`, which writes the addresses
of its data and vtable as `fmt::Pointer` does (`Formatter.pointer`), and a context its `Debug`.
Mutable text writes in-place ASCII case conversions back through its `MutRef`. Standard iterable witnesses retain
drop glue for unconsumed option and deque elements, and standard sums and products compose
through options, results, integer wrappers and durations. A shared reference is the value it
refers to, and a `&mut` of a place the runtime's `MutRef`, which reads and writes the place through closures that capture its variable
(`body/references.rs`). A `&mut T` parameter whose borrow ends with the call (`Lending::Passed`)
is Swift's `inout T`: one decision
per member (`items/inout.rs`'s `member_place`), a trait's requirement deciding for its default
and every impl, so a protocol and its witnesses agree. A body that uses the parameter only as
`*p`, or hands `&mut *p` straight to another `inout`, names the place itself
(`body/lending.rs`); one that captures it in a closure or an async body, keeps it, or borrows a
part of it out makes a `MutRef` over a copy, which a `defer` writes back as the function ends,
unwinding included. A local `let r = &mut place` likewise names `place` directly while every use
of `r` is through `*r` or forwarded immediately to another `inout`; storing, returning or otherwise
using the reference keeps it a `MutRef`; a direct `let ref mut r = place` takes the same
place-binding path as a destructuring pattern. Forwarding a local reference to a runtime object,
including one whose reference layer is already erased in the expression type, hands the class
reference itself as the `inout` place; this includes a trait-object iterator.
`mem::swap`, `replace` and `take` hand such value places
to the runtime as Swift `inout`. A slice hands its mutable view `inout`; a runtime object hands
its class reference `inout`, so mutation still reaches the same object, and a body that names
such a parameter through a reference names the object or the window itself, which is what a
`&mut` of one is written as; and a type parameter,
projection, function value or existential hands its Swift value `inout`. An `inout` function
value is nonescaping, as Swift requires; an ordinary function parameter remains escaping because
Rust may retain it. A user-trait impl takes the requirement's place type when both the requirement
and implementation pass that parameter in place, so associated-type specialization cannot change
the protocol signature. A caller hands an object or a view from a fresh variable, which nothing
rebinds, and an impl of a trait of the standard library's takes one as it is, as the runtime's
protocol does. A trait object's `&mut self` the call only passes is the place of the value its
box or reference holds (`Receiver::Passed`). Where
two arguments of one call are places of one root Swift checks dynamically, each after the first
goes through a temporary written back in a `do { defer }`, so their accesses do not overlap. A
box's `AsMut` and `BorrowMut` witnesses lend a `MutRef` over the value held by the box, both for
a direct call and when generic code is handed the witness. A mutable-view witness that receives
a runtime object is handed `MutRef.of(object)`, a place whose write is intentionally ignored,
because mutation reaches the same object. An impl of a standard trait takes the
object as it is, since its runtime protocol does. A non-settled place is first held in a mutable
variable, since Swift only accepts a variable as an `inout` argument. A mutable runtime object
erased behind `dyn Hasher` or `dyn io::Write` is viewed through a `MutRef`, as those object
protocols require. `Box::write` consumes the uninitialized box representation and makes a box
at the initialized output type; the array intrinsic feeding a vector keeps its array representation.
Values stored by a box or vector retain an owning callable as
their representation; only vector methods that invoke a callback adapt and clean it up. A
trait is a protocol whose `Value` is its `Self` and whose methods are static requirements taking the receiver first: the crate's own (`items/traits.rs`, its
default methods an extension of the protocol, in which the witness of the trait's own bound
is `Self`, and which drops a value of `Self` through the witness's `_dropValue`, a requirement
of every trait with a default, which a trait object's witness meets too), and the standard library's the runtime's (`DebugWitness`, `PartialOrdWitness`,
and an operator's `AddWitness`, of what it takes on its right and gives, `ops/Operators.swift`,
a borrowed hash or tree set's bitwise and subtraction witnesses clone the corresponding lazy set
operation into the owned set Rust returns (`collections/SetOperators.swift`), a `Cow<str>`'s
`+` and `+=` of text or of another `Cow<str>` append as Rust's do, an empty left side becoming
the right side and a borrow first made a string with room for both (`ops/CowOperators.swift`),
a crate's `fmt::Write` its `FmtWriteWitness`, whose provided methods are Rust's defaults and
whose formatter sink dispatches each string and character write through the impl,
a compound assignment's the `AddAssigning` of its operator; a conversion's `FromWitness`,
`IntoWitness` and `FromStrWitness`, `convert/`, with standard parsing witnesses for integers,
floats, `bool`, `char`, `String` and nonzero integers, and owned conversion witnesses for strings,
byte vectors, boxes, boxed slices, options, a `Vec` of a deque or a heap, an `io::Error` of its
kind and an `ExitCode` of a byte; the compiler's own `Copy` of a closure, a
function or `!` the runtime's `Copied`; a view's `AsRefWitness`, `BorrowWitness` and
`DerefWitness`, `borrow/Views.swift`; and `IntoIteratorWitness`, `FromIteratorWitness`,
`SumWitness` and their kin, `iter/Iterables.swift` and `iter/Accumulations.swift`, each chosen
in `witnesses/conversions.rs`); an impl's method that takes a place `inout` meets the runtime's
requirement through a member that forwards to it, handed a `MutRef`'s place, or a copy of the
object or window a `&mut` of a runtime object or a slice is (`items/standard.rs`). A trait object's impl always reaches its vtable witness path,
including its formatting supertraits; a standard `ToString` witness carries the `Display` proof
its blanket impl requires. Likewise, a resolved standard `FromStr` call has one of the back end's
mapped standard outputs, while a resolved slice method has a slice receiver after rustc's
autodereferencing; the absence of any of these facts is an internal IR error. `Error` of a box or
an `Arc` forwards through the pointed error's witness,
including an `Arc<dyn Error>`. Calls written directly as `Index::index`,
`IndexMut::index_mut`, `DerefMut::deref_mut`, or one of the view traits' methods enter that same
trait-call lowering: bounded and crate-defined impls dispatch through their witnesses, while
standard impls use their ordinary indexing, dereferencing, and view paths. A box's `DerefMut`
witness lends a `MutRef` to a value Swift holds in a place and lends an object directly when its
value changes in place. Compound-assignment trait calls always receive rustc's mutable borrow of
their receiver; any other IR shape is an internal error. A crate-defined or bounded
`FromIterator` call dispatches through
that witness before collection-specific gathering; standard collections use their exhaustive
runtime gathering paths. Boxed text and slices, heaps, cows of slices, String from boxed text,
and tuples gathered through `Default` and `Extend` have records in `iter/Accumulations.swift`
and `iter/Gatherings.swift`. `partition` and `unzip` likewise make crate-defined output collections
through their selected `Default` witnesses and add each item through the matching `Extend`
witness, retaining cleanup for both partially built outputs. `CloneWitness` dispatches both
`clone` and `clone_from`, so a bound calls an impl's override while its protocol extension
performs Rust's default replacement; the witness of an impl of the crate's that writes no
`clone_from`, of a type with glue, meets it itself, dropping the old value after the clone takes
its place (`items/standard.rs`), as a collection's `clone_from` calls it element by element. Its
`MutRef` overload copies the target into an `inout` temporary and writes it back with `defer`,
preserving changes made before a panic. Runtime objects use a `MutRef` setter that transfers
replacement state into the borrowed identity, and writes nothing back where the object changed in
place is what is written.
Runtime deques, heaps, and reference cells override `cloneFrom` to preserve their allocation or
dispatch to the value they hold, matching their standard-library impls.
Each panicking `RefCell` operation receives the location of its own call before closure cleanup
wraps that call. A located bounds check or other operation in one of its operands consumes only
that operand's location and cannot hide the outer cell call's.
Collection resolution sends only actual `VecDeque` methods and constructors to deque lowering;
another collection operation there is an internal IR error.
`BTreeSet::get_or_insert_with` searches with the selected `Borrow` and `Ord` witnesses, calls its
producer only for a vacant edge, and validates and drops the produced key at Rust's library
comparison location before inserting it.
Before printing, bindings no generated code reads are written to `_`, preserving evaluation of
their initializers without producing Swift unused-binding warnings.
Binary-heap clone witnesses carry the element drop glue, so a clone panic drops every element
already cloned. Tree default witnesses likewise carry their keys' and values' drop glue into the
empty tree they make. Hash-builder states provide their standard-library `Debug` output.
Array default witnesses carry their fixed length and element drop glue, making each value in
order and dropping those already made when a later default panics. Defaults of weak pointers,
binary heaps, atomics, pinned pointers, manually dropped values, and process exit codes use their
standard representations and selected nested witnesses. `[T; 0]` and a box or an `Rc` of a `str`
or a slice default to empty values, asking no `Default` of what they hold, as their impls bound
none. A slice iterator, mutable slice iterator, vector owning iterator, or `Empty` defaults to the
runtime's empty element source; a collection's other iterators to what the collection makes of
nothing, and `Chain`, `Rev`, `Fuse`, `Enumerate`, `Copied`, `Cloned` and `Flatten` of standard
iterators to the adapter of their defaults, a fuse keeping a `FusedIterator`
(`witnesses/iterator_defaults.rs`, `iter/IterDefaults.swift`); one of the crate's iterators an
adapter holds is stepped through an impl `Default` is not handed, and is refused. A box of an
`OsStr` defaults to an empty one. Mutable slices and strings default to their empty views.
`Deref` of a cell's or a lock's guard and of a heap's `PeekMut` reads what it lends, and of
a `ManuallyDrop` is the value Swift holds it as. `Deref` of a `&mut` reads what its place holds
(`BorrowedThrough`); a `&mut [T]` is viewed as its elements and lent again as the window it is
(`MutSlice.Shared`, `MutSlice.Lent`), and a box lends the place of what it holds, a window of a
boxed slice (`borrow/MutViews.swift`). `Vec::into_boxed_slice` boxes a slice of the vector's
current elements, preserving that mutable window for the boxed slice's `AsMut` witness. A view
witness handed to generic code follows the bound's declaration-form argument: an object target
declared as `U` is lent through `MutRef<U>`, including through a user-trait requirement, and a concrete mutable slice crosses a generic
`&mut U` through a write-through `ArraySlice` place. A projection equality fixing a returned
mutable borrow to a slice selects the same `MutSlice` representation as a directly named slice.
`IntoIterator` of a shared borrow of a vector, an array, a slice, an option, a deque, a heap, a
tree or a hash table is the iterator its `iter` makes (`iter/SharedIterables.swift`); mutable
borrows use their write-through iterator, and results and boxed slices have owned and borrowed
forms (`iter/MutableIterables.swift`, `iter/IterableCollections.swift`). `Extend`
witnesses of deques, heaps, trees, hash tables (with the glue of a key or value they drop), text
(by `char`, `str`, `String`, `Box<str>` or `Cow<str>`) and `()` take the iterator `into_iter`
makes and drop it once done (`iter/CollectionExtends.swift`); one of borrows of `Copy` elements
is the elements' witness. A tuple's variadic `Extend` witness distributes every item tuple to
the corresponding field witness (`lang/Tuples.swift`).
The derives of a channel's send errors, of `AccessError` and of an atomic `Ordering` are the
runtime's, the send errors' over the witness of what they hold. A deque's, a heap's, a tree
set's and a hash set's borrowing iterator and a tree set's range clone by lending the same
elements again at the same position, and a heap's `IntoIter` as its vector's, cloning each element
it has left.
Primitive witness lowering receives only the traits rustc selected for `bool`, `char`, `str`, or
unit. An ordering, formatting, or `Hasher` witness outside those types' actual impls is therefore
an internal IR error rather than a translatable Rust program.
`Cell` and `RefCell` ordering witnesses forward every comparison to the held value, copying a
`Cell`'s value and borrowing a `RefCell`'s value as Rust does.
Hash-table `FromIterator` witnesses carry the state drop glue, so making the iterator or filling
the table drops a custom hasher state if construction panics.
Tuple `Clone` witnesses carry the glue of every field before the last, so a later field's clone
panic drops each clone already made in reverse order.
Calls of a crate or bound's `fmt::Write` impl use `FmtWriteWitness`; the intrinsic formatting
write path consequently receives only the runtime formatter and string representations.
Debug builders own the iterator handed to `entries`, dropping each entry after it is formatted
and dropping the iterator on normal completion or panic.
Text joining receives `&str`; accepted string, box and crate-defined dereference coercions are
therefore already text by the time Swift call lowering sees the separator.
Joining vectors, arrays and slices hands the runtime the elements' drop glue, so a clone panic
drops every clone already placed in the output vector. Generic and crate-defined parts use their
selected `Borrow<str>` or `Borrow<[T]>` witness before joining or concatenation; Rust's sealed
slice traits guarantee one of those borrowed shapes and the matching separator.
A slice binary search by key drops each key made by its closure immediately after that
comparison, including while a comparison panic unwinds.
Slice `fill` calls an element's `clone_from` for every position but the last, then moves the
supplied value into the last position, including cleanup of an unused value and replaced values.
Mutable slice `get` ranges keep writing through the original slice, and `clone_from_slice` calls
the selected `clone_from` in order after checking the lengths.
`Cow<str>` uses the string representation, while slices select `OwnedSlice` and every other
standard `ToOwned` impl selects `OwnedClone`. A crate-defined `ToOwned` impl is its generated
witness: its `to_owned` method makes `Owned`, and its `borrow` requirement forwards through the
selected `Borrow<Self>` impl of `Owned`. Resolved `Cow` calls therefore carry the exact owning
witness for either a standard or crate-defined implementation.
Each type parameter and associated
type of a trait is an associated type of its protocol, retaining a default the Rust trait gives.
A user associated type carries its symbol identity in Swift, and a colliding trait type parameter
is renamed, so Rust names may coincide with generated `Value` and bound members. Each is also the
witness of each bound the
trait or an associated type declares that is no marker (`Bound<index>`, `<Name>Bound<index>`,
`witnesses/associated.rs`), which each impl's witness names from the impl's proofs, so a
supertrait a bound hands on is reached through them (`Witness0.Bound2`), including an `Ord`
associated type's `PartialOrd` comparison witness; a value of an
associated type reached through a user supertrait likewise uses that supertrait's bound witness;
a value of an associated type is dropped by its witness's `_drop<Name>`, and an associated constant is a
static function of each witness, evaluated where it is read. A Rust associated type named
`Value` takes a private stable name because the protocol uses `Value` for Rust's `Self`. A
`dyn Trait` of the crate's is
an existential of the `Object_<Trait>` protocol beside its witness protocol
(`items/objects/`). `Dyn_<Trait>` contains witness-generic `Boxed`, `Placed` and `Lent`
conformers, which hold the value and its drop glue and call the impl witness directly, without
a closure per method; a boxed function pointer uses the same conformer. The object protocol refines each crate supertrait's object protocol, so
Swift performs an upcast itself; its requirements include formatting and `Any` where those are
direct or transitive supertraits. `Dyn_<Trait>` also declares a `Witness_<path>` of each crate
supertrait, direct or transitive. Each conforms to the supertrait's protocol with the object as
its `Value`, and calls the supertrait's methods on the object as the object protocol inherits
them. Generic code bound by a supertrait is handed that witness
(`items/objects/declaration/supertraits.rs`). An object of one of the standard library's traits is the runtime's (`DynDebug`, `DynDisplay`, the other six formatting objects, `DynError`, `DynHasher`, `DynAuto`,
`items/objects/standard.rs`, a `dyn Any` the runtime's `DynAny`, which an `Any` supertrait is
held as and downcasts by the identity of its type (rustc's `TypeId` hash, a caseless enum of the
module per type, `witnesses/names.rs`; `&'static str`'s and `String`'s, the payloads the runtime
makes, are handed the runtime in the program's standard-library table), `items/objects/any.rs`,
each with the drop glue of a value it owns, and a `dyn Iterator`
the runtime's `Iter` of its items, whether boxed, borrowed mutably or shared, or held by an
`Rc` alone or in a `RefCell`, whose allocation and borrow flag remain shared). Calling
`Any::type_id` on another standard trait object dispatches statically and identifies that object
type rather than its concrete value. One held in the last field of a struct of the crate's, or a
struct nested there, makes the struct again around it, behind a box, a reference or an `Rc`
(`items/objects/levels.rs`, `fields.rs`, and `iterators.rs` for a `dyn Iterator`); behind a `&mut`
the struct is a `MutRef` that makes it again each time it is read and writes its other fields back
to the value it was made of. An operator's object (`dyn Neg<Output = i32>`) is a `DynAuto`, whose
impl of its operator generic code is handed is the runtime's `HoldingObject` one at `DynAuto`,
never called, as Rust applies no operator to an unsized value (`ops/HoldingOperators.swift`). `Any` of a `dyn Any` is the runtime's
`DynAny.Vtable`, and of an object whose trait has `Any` as a supertrait its namespace's
`AnyVtable`, each generic at the identity of the object's type, which the vtable proof carries
last: `TypeId::of` of it gives that, and `type_id` of a value, which generic code asks of the
witness (`AnyWitness.typeId(of:)`), the identity of the value the object was made of. A
`self: Box<Self>` method is handed
the box it was made of. A pin is what it pins, so a method taking `Pin<&mut Self>`, `Pin<&Self>`
or `Pin<Box<Self>>` is held as one taking the pointer it pins. A mutable projection of a
`Pin<Box<T>>` is a `MutRef` over the box's value, so writes keep the box as their place. An object of a trait with
associated types names each by the name the trait's protocol gives it, which the object's own
witness declares; a type parameter of the trait is a primary associated type of the object
protocol too, before them, so `dyn Convert<u64>` is `any Object_Convert<Swift.UInt64>`. A
`self: Rc<Self>` or `self: Arc<Self>` method is a requirement generic at the object's `Rc`, which
the call hands first and consumes, and of which the conformer hands the impl an `Rc` of the value
sharing its counts (`Rc.handedOn`, `lang/Unsized.swift`). A concrete value converted to `Box<dyn Error>` carries the `Error` proof
the standard conversion requires; text takes the standard library's dedicated error path. Calls
of `Error::source` through `Box` and `Arc` use the held error's witness, including when a box
holds a concrete error or an `Arc` holds an erased one.
Upcasting a user trait object to its `Debug` or `Display` supertrait makes the corresponding
runtime object from the vtable's formatting entry and retains the owned object's drop entry.
An `Error` supertrait makes `Display` and `Debug` the object's own formatting, reached through
the impl's `Error` witness, and adds `Error_source` to the object protocol; the object's namespace
declares its `Error` witness, which generic code bound by `Error` and the object's own witness
are handed, and an upcast to `dyn Error` makes the runtime's `DynError` of the object.
Upcasting a `dyn Error` to either formatting supertrait does the same from the runtime error
object's `Debug` or `Display` witness. An upcast held by an `Rc` makes the supertrait object
through the same allocation and counts, retaining the source object's drop entry where the
supertrait is a formatting object.
An `Iterator` supertrait adds its fixed `Item` and borrowed and owning iterator views to the
object protocol. Direct iterator calls and upcasts use those views and the impl's inherited
iterator witness. The namespace of an object whose trait has `Iterator` as a supertrait, directly
or through supertraits of the crate's, declares an `IteratorView` of it, and the runtime's
`IteratingObject` of that view is the object's `Iterator`: generic code bound by `Iterator`, or
by the trait, steps the value the object was made of in place through the view's held iterator,
and takes it by value through the owning one (`declaration/iterator.rs`,
`iter/IteratingObject.swift`). An `Item` the trait itself binds (`trait Stream: Iterator<Item =
u32>`) is no generic of the object's witness, which names the bound type in its place.
A supertrait of the standard library's the runtime has an object of (the formatting traits but
`Display` and `Debug`, `PartialEq`, the views, `Deref`, `DerefMut`, `ToString`, `fmt::Write`,
`io::Write`, `io::Read`, `io::BufRead`, `io::Seek` and `Hasher`) is a requirement of the object
protocol that gives that runtime object of the value, made by the impl of the supertrait the
value's impl stands on, and the namespace declares a `View_<Trait>_<Bound>` of it. The runtime's
`Viewed…` witness of a view hands every call to the runtime object's impl, so a call through the
object, formatting by the supertrait and generic code bound by it reach the value's own impl, and
an upcast to the supertrait's object is that object (`items/objects/viewed.rs`,
`lang/ObjectViews.swift`, `io/ObjectViewedWriters.swift`). A dereference's object names its
`Target` as an `Iterator`'s names its `Item`. An object of `Termination` handed to generic code
takes the runtime's never-called impl (`process/HoldingTermination.swift`), as Rust never reports
an unsized value, and so does one of `IntoIterator` (`iter/HoldingIntoIterator.swift`), and one of
`SliceIndex`, generic at what it indexes and reaches, each borrowed and lent, as generic code
bound by it names them, as Rust indexes by no unsized index (`slice/HoldingSliceIndex.swift`).
Each `HoldingObject` impl is generic at the object it is of (`lang/HoldingObject.swift`). A
supertrait of those traits, or of the operators, is held (`Inherited::Held`,
`items/objects/holding.rs`): the object's witness names that `HoldingObject` impl at the object as
the supertrait's bound, generic code bound by the supertrait is handed it, each type the trait
leaves open is the object's, and an upcast to the supertrait's object is a `DynAuto` that drops
the value as the source object does. An `IntoIterator` supertrait's witness is generic at the
impl of `Iterator` of what it makes (`ObjectHeldIterator_<Trait>_<Bound>`), which the vtable proof
carries after those of its own trait's associated types. A
`PartialOrd` supertrait's object compares for equality by the value's impl of the `PartialEq` it stands on,
which no impl of the trait names: each conformer is generic at it (`ObjectImpliedEq_…`), and the
object is made with the impl the object's proof carries. A `DoubleEndedIterator` or
`ExactSizeIterator` supertrait is an iterator supertrait whose item its `Iterator` names: the
conformer's iterator steps the value from the back, or asks its length, by those impls
(`BorrowedBack`, `BorrowedExact`, `BorrowedBackExact`, which needs the conformer to say both
stand on one `Iterator`), of the first trait with iterator supertraits the object's trait reaches
(`iterator_source`, which both the conformer's iterator and that requirement follow), and generic code bound by them takes the runtime's
`BackIteratingObject` and `ExactIteratingObject` of the iterator view. An object of the standard
library's, or one a trait of the crate's views the value as, is the object of a supertrait of its
trait by its runtime type's own upcast (`upcastRead`, `upcastDeref`, `upcastBorrow`,
`upcastPartialEq`, `upcastIndex`, `lang/StandardUpcasts.swift`). A `dyn BuildHasher` is the runtime's
`DynBuildHasher` of the hasher it makes, whose impl is generic at that hasher's impl, which the
vtable proof carries. A supertrait of the function traits is the function the value is, the
`Owning` a `dyn Fn…` is, which each conformer keeps from where the object is made (handed the
vtable shim's locations where it tracks its caller) and the object protocol gives
(`items/objects/callables.rs`): a call of the object, its upcast to the function's object, which
the driver makes a `TraitObjectUpcast`, and a borrow of it handed where generic code takes a
function are that `Owning`.
The object's witness is generic at the impl of each bound its trait declares on an associated
type (`ObjectAssociatedBound<index>_<position>`, `shape/bounds.rs`), which the vtable proof carries
in the order the trait declares them, at the types the object fixes; the witness of a supertrait
whose associated types are bound is not declared, as only an object of that trait is handed what
it is generic at.
Associated types fixed by the object are primary associated types of
its protocol, including the fixed type parameters and associated types of a user supertrait;
one declared with `where Self: Sized` is absent from the object as Rust requires,
and its `Witness` is the impl generic code is handed. A method requiring `Self: Sized` is absent
from the object's vtable, while its full trait witness supplies an unreachable implementation so
generic code using the object-safe part of the bound can still accept the object. An `Rc`, a
`Weak`, a `Ref` or a `RefMut` of one, or of a `Cell`, a `RefCell`, a `Mutex` or an `RwLock` of
one, and a box of such a cell or lock (`Rc<dyn T>`, `Box<Mutex<dyn T>>`), is the runtime's
`unsized`, which shares the counts of the allocation it was made of and the borrows of its cell
or the state and poison flag of its lock (`lang/Unsized.swift`); a `ManuallyDrop` is the value it
holds, made an object that drops nothing. A handed
`PartialEq` witness also says whether `Eq` holds, preserving `Rc`'s identity specialization. A
`Debug` witness similarly preserves a generic iterator's trusted random-access specialization. A
A borrowed callable keeps its pointee's callable signature when adapted for a library call. A
callable represented by the runtime's owning object supplies its drop glue when a generic value
holds it. A const parameter is none of Swift's: a type keeps none, and a function of a module or of a type's own
impl is handed the value of each of its impl's and its own after its witnesses
(`items/consts.rs`), then the layout of each a sort in it reads (`layouts/`, `layout<index>`),
which a call passes from its const arguments and its site; a trait's method is handed the value
of each of its own after what its own type parameters build, by requirement, member and default
alike, which each call through the trait hands. A constant generic code computes of its const
parameters, under `generic_const_exprs`, is a caseless enum of `ConstValue` generic at the kinds
of those in scope, whose `value` is the operation over theirs or, where rustc keeps the constant's
body (a call of a `const fn`, an integer's method, a type's size), that body lowered as the item it
is written in lowers it, the enum generic at the layouts that item is handed too
(`items/consts/computed.rs`); the driver resolves each such body with the module that names it
(`Module::computed`). A layout is a type too, of the
runtime's `TypeLayoutKind`: one the module knows is a caseless enum of it (`_Layout<index>`),
and one of a type built of parameters (a tuple, an array, a struct or an enum of them) a caseless
enum generic at the layouts of its atoms, the parameters and projections it holds, which
composes theirs as rustc lays the type out (`_Composed<index>`, `layouts/kinds.rs`); so what an
item is handed is only its atoms' layouts, finite whatever types reach it. A non-ADT handed to
`mem::discriminant` therefore always carries its type layout. The instantiated
composed layout kind whose identity generic code reads looks it up in the program's table
(`TypeId.composed`, which `StdLocations` holds), by rustc's hash of the type as its item writes
it and its atoms' identities. One only a hash
map's growth reads, which may be missing, is a type of the runtime's `TableItemsKind`, whose
layout is optional (`TableItems.Of`, `TableItems.Missing`); one composed of such atoms binds
each and is missing where any is.
`size_of`, `align_of`, their `*_val` forms, and `Layout::new` read these layouts directly:
concrete queries use rustc's known answer and generic queries read the handed layout type. A
trait object retains the concrete `RustLayout` from its unsizing coercion for dynamic `*_val`
queries; `offset_of!` remains the constant rustc resolves. Every `Need` in generated code is lowered inside the function,
witness or member scope whose classified requirements supply it; meeting one outside such a
scope is an internal error. A trait impl's witness is generic at each one its record is handed,
which a proof's site gives; a direct call carries those before the selected function's layouts
and its trait method's requirements. The witness is also generic at the drop glue of each type
parameter whose values it may drop (`DropGlue`, `drops/glues.rs`), as a protocol's requirement
takes no more than its own, and at that of what each of its bounds gives itself, which whoever
names the witness hands, once for each bound however many of its other bounds reach the same
type (`drops/projected/witnesses.rs`), and at a type of each const parameter of its impl (`ConstValue`,
a caseless enum of the module per scalar or structural constant a proof names,
`items/consts.rs`). Functions and a type's `_drop` take those kinds as metatypes, so a const
parameter can be read, handed on to another witness, or handed to its destructor. What a trait method's own type parameters build that an impl's method or its default
sorts by, each call of the method hands after the witnesses of its bounds, by requirement,
member and default alike (`Required<index>`, `layouts/required.rs`), and a direct call of the
member hands it from its site after what the function itself needs. A trait method's own type parameters whose values it may drop are handed their drops
after its witnesses, by requirement, impl and default alike (`generics/methods.rs`), generic code
asks an `Ord` it is handed for its `maxDropping`, `minDropping` and `clampDropping`, handed the
glue of what they drop, as an iterator's `max` and `min` of items with glue do, a bound by
`IntoIterator` drops what it makes through `_dropIntoIter` (`GluedIterable` for an iterator of
the crate's), and an impl that takes a runtime object where its trait takes a `&mut` of a type
parameter meets the requirement with an overload that reads the `MutRef`; where that method also
returns the mutable object, the overload returns a `MutRef` that reads it and transfers a
replacement into it. A slice mismatch is adapted between that generic `MutRef<ArraySlice>` and
the runtime's mutable window, in both directions (`items/lent.rs`, `slice/MutSlice.swift`).
A function generic code is handed as a value is a closure that hands it what the call chose
(`generics/values.rs`), as is a function of a constrained inherent impl (`body/closures.rs`). A
callable parameter of an impl or trait is its Swift function signature where it owns no drop
glue, and otherwise the runtime's `Owning`, which runs the captured values' Rust drop glue when
the callable is consumed. Bounds and proof slots stay aligned even where a callable or concrete
bound emits no Swift witness. An inherent impl at given types extends the type, each function
declaring the impl's type parameters the type does not hold in their places but those it takes
as functions, which the type the
call names gives. An impl at selected const arguments uses unique private member names because
Swift erases those arguments, and each call names the member of the impl Rust selected
(`items/inherent.rs`, `index.rs`); a value naming one of its functions is named at that same
concrete type, and is wrapped when its Rust reference parameter is Swift `inout`. The resolver
represents every tracked, generic or trait function value with the call or trait metadata its
lowering needs; meeting one as an unannotated item is an internal diagnostic. A standard-library
function value is likewise a resolver-made closure around its ordinary call, so meeting its call
record directly is internal. Every user function value is accepted only after its crate's
definition is linked into the resolver index, so meeting one without that definition in Swift is
internal. A generic function value instantiated with a directly represented runtime object adapts
its `&mut T` parameter to either the callee's Swift `inout` or its `MutRef`; the `inout` form
transfers a replacement back into the lent object when the call ends. A function value whose
generic bound is a protocol of Swift's calls the constrained function directly: the concrete type
already conforms, and no Rust witness argument is needed. A closure handed by shared or mutable
reference to a function's callable type parameter is first represented with its borrowed
ownership, then wrapped to accept the caller locations generic calls carry. What a projection a type holds gives is dropped by the glue the type is handed for it, whatever
trait the projection is of. `PhantomData`'s `Debug` writes the name of the type it marks, which a
caseless enum of the module gives (`witnesses/names.rs`).
When a generic type holds a parameter bounded by a function trait, its `_drop` sees that
parameter as the same runtime `Owning` used by its methods and drops the closure's captures.
An explicit bound by `Drop` hands no separate witness: the generic value's ordinary drop-glue
parameter performs the drop.
A standard error whose `source` is always `None`, including thread-local and channel errors,
uses the runtime's `Sourceless` witness over its standard `Debug` and `Display` witnesses.
A trait impl is its witness, a caseless enum named for the impl's place among its module's
impls (`impl0`, renumbered where an item of the module has the name) that
conforms to the protocol, generic at the impl's type parameters and the witnesses of its
bounds (`items/impls.rs`); a type parameter named like an associated type takes a private
generated name in that witness, leaving the associated type's protocol name intact. Its methods
are named as the protocol names them
(`partialCmp`). Generic code is handed the witness of each bound on a type parameter or a
projection that is no marker, as a bound on any other type is proved where it is written
(`generics.rs`'s `witnessed`): a type parameter `Witness<index>` that conforms to the bound's protocol,
whose `Value` is the bound's type, and a parameter of its metatype after the function's own,
which a call passes the witness its proof selects (`witnesses/`): the crate's impl's, at
the proof's types and nested proofs, or the runtime's, a generic one at the witnesses its
nested proofs select (`Vec<Swift.Int32>.Debug<Integer<Swift.Int32>.Debug>`). A tuple's are
structs over a type pack of its fields' witnesses (`lang/Tuples.swift`: `TupleDebug`,
`TuplePartialOrd`), since a Swift enum cannot declare one, and an `Option`'s the runtime's
`Option<T>`; a vector's `Clone` witness is also handed its elements' drop glue where a later
clone that panics must drop those already made. A vector's, array's, or deque's `IndexMut<usize>` witness lends a scalar element
through `MutRef`, while an element represented by a runtime object is lent as that object itself.
Vector, array, and slice range witnesses use the selected `RangeBounds` witness and lend a
`MutSlice`; their shared witnesses return an `ArraySlice`. The `str` and `String` range witnesses
similarly preserve their shared or mutable text view. Hash-map and tree-map witnesses carry the
selected borrowed-key hashing, equality, and ordering proofs. A box's `DerefMut` witness makes the
same distinction for its contents. A mutable reference's
`Deref` witness reads its `MutRef`, and its `DerefMut` witness lends that place. Pins delegate to
the pointer they pin; cell and lock guards lend the place they guard. A `DerefMut` or `IndexMut`
bound whose associated target remains generic carries its mutable-borrow representation as the
witness's unconstrained `Lent` associated type (`witnesses/places.rs`,
`witnesses/associated.rs`).
A `SliceIndex` witness (`slice/SliceIndex.swift`) has a `get`, `getMut`, `index` and `indexMut`
for each index of a slice or of text. A position is lent through `MutRef`, or as the object
itself when the element is a runtime object. A range is lent as a `MutSlice` or a `MutRef<Str>`,
and a pair of `Bound`s the same way. Its `Lent` is pinned where a bound fixes its `Output`.
Generic code indexes a slice, a vector or text by a type parameter through the witness
(`calls/indexing/generic.rs`). The `Index` and `IndexMut` it hands on are the runtime's `IndexBy`
and `IndexMutBy` over the witness (`witnesses/slice_index.rs`).
A `ToString` witness is the standard blanket impl at the `Display` proof trait
selection necessarily nests. Repeated bounds naming the same supertrait use the first witness
slot, since Rust coherence makes every route select the same impl. A `BuildHasher` witness calls its associated hasher `Hashing`, so
Rust's `Hasher` projects as that witness's `Value`, and an equality fixing it constrains the
same type; its declared `Hasher` bound is the `Hashing` witness itself. Generic code using that
projection is handed its drop glue. The `Borrow` bound of `ToOwned::Owned` is the runtime's
`OwnedBorrow` adapter over the same `ToOwned` witness. An impl of `ToOwned` of the crate's
forwards the runtime's cleanup overload to its Rust method, whose translated body already
performs Rust's unwind cleanup, and borrows its owned value through that declared `Borrow`
proof, propagating a panic from the impl. A pin is the value it pins; dereferencing an optional
pinned box reads or lends the box's value. `Option::as_deref` of a cell or lock guard reads the
guard's `value`, while an optional `Arc` reads the shared value.
A tuple of one field uses the witness nested in its `Tuple1` representation for
ordering and hashing too. `Result` orders `Ok` before `Err` and values of one variant by the
selected payload witness. A
standard witness is requested only after rustc selects the impl. Witness combinations absent
from Rust, such as `Copy` of `String`, `Ord` of a float, or `Hasher` of an integer, are internal
IR errors rather than unsupported Rust programs. A
`for` loop (`body/loops/`) is Swift's own over an array's or a vector's
elements or a boxed slice's, a loop over the integers of a range the runtime's `Integer` steps,
or one over what an iterator's `next` gives: the impl's of an iterator of the crate's or a
bound's, reached through any `&mut` or box of it, and otherwise the runtime's, a box of one and
the places a `&mut` of a slice lends included. One over values with glue (`loops/owned.rs`) steps an iterator the
loop owns, which its scope drops once the loop ends, as a panic unwinds and on each way out,
and each item is owned by the body it runs. What a parameter's, a closure parameter's or a
loop item's pattern binds is owned inside what owns the parameter, so it is dropped before what
the pattern leaves of it (`owned.rs`'s `owning_layers`). Arrays and vectors given up to such a
loop are runtime-stepped, while element, place and integer loops borrow or hold only values with
no glue; a glue-bearing item or iterable therefore always enters the owned path. Every iterator
of the standard library is a subclass of the runtime's `Iter` of its items. An iterator whose concrete class is
observable through `Debug` keeps that class as its generated type (`Peekable` does too), while
other iterators are written as `Iter`. Their `Debug` is Rust's (`iter/Debug.swift`): a `Zip`
of two `TrustedRandomAccessNoCoerce` iterators writes `Zip` alone, as rustc's specialization
decides of the concrete types (`ProofSource::OpaqueZip`), and a `Fuse` of a `FusedIterator`
keeps it once it ends (`fuseFused`); an integer range is the runtime's `RustRange`, and `start..`
its `RustRangeFrom`, which steps on as the crate checks overflow, each its own iterator), an
object. A `&mut` of a replaceable iterator is the object; one of a nonreplaceable adapter is a
`MutRef`, whose value an iterator call reads so assignment can still replace its place. A range of anything else is a value of the
runtime's that holds its ends (`ValueRange`, `ValueRangeInclusive`, `ValueRangeFrom`), and
generic code uses that value form because a type parameter supplies no concrete stepping
operation. A range of integers or `char`s handed to generic code that holds a range of its
parameter crosses the call as its ends, an inclusive one with what stepping it left, and back as
the runtime's iterator of them; a `&mut` of one crosses as a place of its ends
(`crossed/adapters.rs`, `ops/RangeCrossings.swift`). Where a bound makes the range an iterator,
as `Range<T>: Iterator`, a `for` loop over it and its iterator methods step it through that bound,
whose witness steps the ends as the runtime's iterator does (`IteratingValue`,
`iter/IteratingValues.swift`). `MaybeUninit<T>` is an optional storage slot, while `Box::new_uninit` and
`Box::write` make and initialize the runtime's box without observing the empty slot.
`Box::leak` borrows the box itself for good: a `MutRef` of its `value`, the object where a `&mut`
is one, a `MutSlice` of a boxed slice and the `Owning` of a boxed function.
`..end`, `..=end` and `..` are `RustRangeTo`, `RustRangeToInclusive` and `RustRangeFull`
(`ops/RangeValues.swift`, `ops/RangeTo.swift`), each with the impls Rust derives for it, which
index slices, vectors and text, drain them and bound a B-tree's `range` as Rust's do
(`calls/ranges.rs`, `calls/indexing/ranges.rs`, `calls/trees/range.rs`); each adapter and consumer is a
method of it (`calls/iterators/`). An iterator of the crate's, or one a bound hands in, is
stepped by its witness of the runtime's `IteratorWitness` where the standard library holds it
(`Stepped`, and `Borrowed` behind a `&mut`). Its `DoubleEndedIterator` and
`ExactSizeIterator` witnesses select capable holders independently or together, preserving
`next_back` and an overridden `len` for both owned and mutably borrowed iterators. Every
`IteratorWitness` and `IntoIteratorWitness`
drops a value it steps or makes one of through `_dropValue` (`IteratingAs` by the iterator's own
`drop`, a borrow's not at all), and a crate impl's witness is an `IteratorImplWitness`, whose
`_dropItem` lets Rust's default `nth`, `count` and `last` drop what they pass over, the holders forwarding `count`, `last`, `fold`,
`try_fold` and `for_each` to it, and a holder that owns the iterator the provided consumers of one
closure (`any`, `all`, `find`, `position`, `find_map`, `reduce`, `max_by`, `min_by`), which
Rust's `&mut I` forwards none of (`iter/OwnConsumers.swift`), so the runtime's consumers call an
impl's own where Rust's do. Its `DoubleEndedIterator` witness requires `rfold` and `try_rfold`,
which the double-ended holders fold from the back through.
An impl's `fold`, `rfold` and `for_each` take the witness's ordinary closure rather than the
caller-located callable convention of unconstrained generic functions, and its consumers a plain
throwing one (`items/folds.rs`), so defaults dispatch through its override, and a call of one
hands its closure the same way. An impl's nightly `try_fold`, `try_for_each` and `try_rfold`
similarly take the
witness's plain throwing folder and represent their `Try` result parameter as
`Flow<Accumulated, Stop>`; `Try::from_output` makes `.proceed`, so short-circuiting defaults
dispatch through the override. A call of `try_find` or `try_reduce` is the runtime's of the
`Option` or `Result` it gives (`iter/TryConsumers.swift`), a `ControlFlow` being held as a
`Result`. Every other provided method is a requirement of the runtime's
`IteratorProvidedWitness`, `DoubleEndedProvidedWitness` or `ExactSizeProvidedWitness`
(`iter/Provided.swift`), declared as the back end lowers a trait's method: generic at the
method's own type parameters and the witness of each bound the trait declares it with, then the
glue of each own type parameter and the caller's location. An impl's own of one meets it through a
member in that shape built from the trait's declaration at the impl (`items/impls/adapted.rs`),
and its witness's `owns` names the methods it writes. A call through a bound asks `owns` and calls
the requirement where the impl writes one; else the impl's own of a method the default reaches,
as the default reaches it (`ne` through `eq` and `eq_by`, `lt` and its kin through `partial_cmp`
and `partial_cmp_by`, `cmp` through `cmp_by`, `is_sorted` through `is_sorted_by`, and the keyed
ones through `map`), whose comparison or closure a helper of the runtime's makes
(`iter/ProvidedDefaults.swift`), handed the location in the standard library where the default
calls it (`ProvidedMethod::reached_at`), which one that tracks its caller reports; else the
standard library's (`calls/provided/`). The runtime's `nth` and `nth_back` reach an impl's own
`advance_by` and `advance_back_by` the same way. A method of `&mut self` called on an iterator
of the crate's or a bound's is handed the iterator itself, so its holder behind the borrow runs
the impl's own consumers (`reachesOwn`, `iter/BorrowedCapabilities.swift`); one that takes `self`
through a `&mut` reaches only what Rust's `impl Iterator for &mut I` forwards. The default of
each requirement is never reached. An impl's own `try_find` and `try_reduce` are short-circuiting
folds the runtime's holders carry, as `try_fold` is, their result `Residual::TryType` the flow of
the same stop. An impl's own `try_collect` gives `<<Item as Try>::Residual as
Residual<B>>::TryType`, which Swift cannot relate to the concrete type an impl of a concrete item
gives without generic associated types: its member hands the impl's method the requirement's
witnesses through bridges that read the same values at the impl's types, and casts what it gives
back (`result/TryBridges.swift`), by `unsafeBitCast` between types Rust's typing makes identical.
Generic code bounded by `Try`, `FromResidual` or `Residual` is handed their witnesses
(`result/TryWitnesses.swift`), the standard library's impls of `Option`, `Result`, `ControlFlow`
and a `Poll` of a result among them, and `Try::from_output`, `branch` and
`FromResidual::from_residual` call them, the last handed its location, which `Result`'s reports
what it converts at and an impl that tracks none drops; in a short-circuiting fold an impl writes
its own of they are the runtime's flow, and so is `?` on the fold's result.
A `&mut` of a standard one that a method takes by
value is the runtime's `ByRef`, as Rust's `impl Iterator for &mut I`; a box or a `&mut` of
another iterator handed to generic code is witnessed by `Box.Iterator` or `MutRef.Iterator`,
which hand what Rust's impls forward to the reached iterator's impl and run Rust's defaults for
the rest (`witnesses/iterators.rs`), and a `dyn Iterator`'s own impl is the runtime's
`IteratingAs` of its `Iter`; and what is only
`IntoIterator` is made one as its impl makes it (`receivers.rs`); `collect` gathers into the standard
library's types (`collect.rs`), and `sum` and `product` into numbers, durations and options and
results of any type that is `Sum` or `Product`, nested or of the crate's, whose own impl the
innermost is made by (`accumulated.rs`); each drops its iterator as its fold ends or unwinds,
and the total a `None` or an `Err` ended, as Rust's do. A standard iterator's `Clone` is the runtime's witness of the
class its Rust type makes it (`witnesses/iterators.rs`, the runtime's `iter/Clones.swift`), at
the witnesses of what its impl's bounds clone, each iterator it adapts held as an `Iter` of its
items, which `IterClone` narrows to the class it is; a closure it calls is itself where it holds
nothing a clone copies, and is refused otherwise. Result and exact-chunk iterators, string
match iterators, and hash and tree set operation iterators preserve their remaining position
and any peeked item in the cloned runtime class. `cycle` is the runtime's `CycleIter`, which
runs the iterator, then clone after clone of the one it cloned as it was made. An iterator of
items with glue is made with their drop (`Iter.dropping`), which the runtime's methods run
wherever Rust's drop an item they pass over, reject or replace, and an owning one runs on what
it still holds as it drops; every runtime iterator has glue that calls its `drop`, including an
adapter whose closure and a witness-made iterator are absent from its visible IR arguments. A
scan is handed the drop of its state, and lends a runtime object as that object. Each adapter's drop
is what it adapts', and a method drops a closure argument before the iterator it consumed, once
it is done and as it panics (`calls/iterators/mod.rs`). A shared borrow of a slice is a Swift
`ArraySlice` of what it borrows, which counts from where it begins, so the runtime's `Slices`
reads it by position and slices it at a range as Rust's `Index` checks one
(`calls/indexing.rs`); a mutable one is the runtime's `MutSlice`, a window of the vector, the
deque, the boxed slice, the array place or the slice it borrows, which it reads and writes in place (`slice/MutSlice.swift`,
`body/references.rs`); its `Default` is an empty mutable slice, so `mem::take` rebinds the
reference without changing what it viewed. A sort is handed the slice as the elements it views, sorted by the
runtime's `Sorts` by the layout of what they are (`calls/sorts.rs`); a slice pattern tests its
length and reads its elements by position, its rest a slice of the same kind
(`patterns/slices.rs`). A mutable slice of a vector, array, or boxed slice keeps its owning
storage in the runtime's `MutSlice`; writes through a boxed view are written back to the box
(`body/references.rs`, `slice/MutSlice.swift`). A boxed array unsized to a boxed slice keeps the
same elements in an `ArraySlice`, whose box glue drops every element in order. An array behind
any other pointers and cells unsized to a slice keeps each: an `Rc` or a `Weak` its allocation's
counts, a box moves, and a `Cell` or a `RefCell` of the slice is one whose elements and borrows are those of
the cell of the array (`Cell.sliced`, `RefCell.sliced`, `body/coercions/slices.rs`). A `Mutex` or
`RwLock` slice view likewise shares the array lock's monitor, holder and poison state. The remaining
direct-slice borrow and non-vector,
non-array mutable-slice branches cannot follow the resolver's accepted borrow and coercion forms
and are internal diagnostics. A `&mut` of an object that can transfer its complete state is the
object itself, as are a pin of one, a `Context`, and a `dyn Future`, which nothing is assigned to;
other runtime objects, including cells, counted pointers, synchronization objects, atomics and
futures, use a `MutRef`, so assignment replaces the place without changing aliases of its old
state. A requirement of a runtime protocol takes such an object itself and hands the impl's
`inout` method a variable of it (`items/standard.rs`). A `&mut` of a value that is not changed in place is formatted, compared and hashed
by its value's impls, through the runtime's `MutRef`'s witnesses. A slice's `partition_point` uses
Rust's exact binary-search probe sequence. Resolved slice `to_vec`, vector `Extend`, and vector `drain` calls retain their
slice or vector receiver shape after autodereferencing; another receiver is an internal IR
error. Text searches accept every sealed standard-library pattern shape, including character
arrays and slices and shared or mutable borrows of predicates; text indexing lowers through the
indexing path rather than its standard-call fallback. Every formatting impl of a mutable reference forwards
through `MutRef` to the referred value, including integer radix and floating-point exponent
formatting. A type's drop glue (`drops/`) is its `_drop`
for a struct or an enum (`drops/adts.rs`), its destructor then its fields, a generic type's
handed the drop glue of each type parameter, as generic code is, which it hands its destructor,
and each part's for a tuple, an array
or a collection, the rest running as a panic unwinds once one panics; a type of the standard
library's is classed by what it holds (`drops/standard.rs`). Standard calls are handed the glue
they need at each supported cleanup point: `Cell::set` drops the old value after installing its
replacement, default `Clone::clone_from` installs the clone and then drops the old target, an
unwrap or an expect of a `Result`,
handed the drop of the part it gives up as it panics, `vec![value; n]`, which drops the
value where no element takes it and the clones made so far as a clone panics, a vector's
`truncate`, `clear`, `retain`, `dedup` and their kin, `resize` and `drain`, handed the drop of
its elements, which drop what they remove as they remove it, as Rust's do, an option's
`get_or_insert`, which drops an unused fallback before returning the existing place, a result's
`into_iter`, which drops an error before returning an empty iterator, and `unwrap_or_default`,
which keeps its error live while making the default and drops it before returning, a tuple's clone,
which drops the clones it made, last first, as a later one panics (`calls/clone.rs`), the methods of
an iterator that drops its items itself, array `map`, slice `fill_with`, keyed choices, sorts and
selections, and those of a B-tree, a deque or a heap that drop what
it holds, each where Rust's does, and those of a hash map or set that drop what it holds, handed the runtime's `EntryDrops` of its keys and values (`calls/hash_drops.rs`), which
drop them where hashbrown's do: an insert the key it is given where an equal one is held, and
the value then the key as a hash or a comparison panics; a removal the key it held; an entry
the key it is given where it is occupied, and a vacant one its key as it drops or as its value
panics as it is made; a `clear`, a `retain` and a drain's iterator what they remove, the rest
undropped once one panics; a `reserve`'s rehash in place what a hash that panics leaves
unplaced; an `extend`, and a map gathered from an iterator, the value an equal key held and the
iterator once it is done. A hash map's or set's drop is its state's, then its entries' in the
order it iterates, the rest undropped once one panics, as hashbrown's. Hash collection
constructors and conversions are routed before method lowering; an unrelated collection
operation reaching hash method lowering is an internal IR error. An entry's
`Occupied` and `Vacant` are the entry itself, which a pattern tells apart (`isOccupied`), and
their methods the runtime entry's (`calls/entries.rs`). `?` reads the shape of what it is
applied to from its type, a `Result`, an `Option` or a `Poll` of either, converts a result's
error through the `From` witness Rust selected, and gives back the residual the function returns
(`body/coercions/tries.rs`). A user-defined `Try` keeps rustc's desugared match. Its
`ControlFlow` uses `RustResult`, with `Continue` as success and `Break` as failure, including its
`?` branching. A local with glue
(`body/owned.rs`) owns what follows it in its scope: a `do throws(Panic)` whose `catch` drops
it through the runtime's `Panics.unwinding`, after which it is dropped where the scope ends,
and a `return`, `break` or `continue` drops it before it leaves. A local that may move out has
a flag, read through `Live.holds` so Swift does not warn of a drop a move left unreachable on
one path. A local a part of which moves out on its own has a flag of each such part with glue,
cleared where it moves, and drops what it still holds part by part, of the variant it is where
it is an enum; arrays use rustc's fixed pattern length and preserve its element cleanup order
(`body/parts.rs`); what a
pattern binds with glue is owned by the code it guards. A pattern that takes apart a temporary
clears the per-part flags of what it binds, so the temporary's scope drops only what remains
(`patterns/matching.rs`, `patterns/left.rs`). A function of a module
or of a type's own impl is handed, after its witnesses, the drop glue of each type parameter
whose values it may drop, as a witness is: a type parameter of the runtime's `DropGlue`
(`DropT: DropGlue`, `DropT.Value == T`) and its metatype (`_ dropT: DropT.Type`), which its drops
call (`DropT.drop(value)`), so it can hand its own glue on to a witness it names; and so is a
destructor, by its type's `_drop`, after the const kinds of the dropped ADT instantiation. In a trait's default, `Self` drops through the trait's glue
enum beside its protocol (`<Trait>_Glue<Self>`, which calls the witness's `_dropValue`), and a
trait type parameter through its own glue enum, which calls the witness's drop requirement for
that associated type; any other trait's method is handed none, but a crate's `Sum::sum`, `Product::product`,
`FromIterator::from_iter` and `Extend::extend` drop the iterator or the iterable they take
through the witness of its bound (`IteratedGlue`, `IntoIteratedGlue`,
`drops/glues.rs::iterated_glues`), and a parameter of a protocol of Swift's needs none. It is
handed the same for what each bound by `Iterator`, `Future`, `IntoIterator`, `Deref`, `ToOwned`,
`Index`, `BuildHasher`, `Try` or `Residual` of a type parameter gives (`DropItem0`, `DropOutput1`,
`drops/projected.rs`), which a call makes of the type its proof's impl gives, or hands on from
its own. A trait's method is handed it for its own bounds after the glue of its own parameters,
as its requirement declares it, a trait's of the crate's and the runtime's provided methods of
the iterator traits alike; an impl's member that meets a requirement numbered otherwise is
handed it by name through its adapter (`items/impls/adapted/forwarding.rs`). Within a
short-circuiting fold an impl writes its own of, what stops its flow is the fold's result
parameter. A concrete `IntoIterator` proof uses `IntoIteratorGlue<Witness>`, so its selected
`IntoIter` type and its glue remain identical. Projection glue follows user and standard supertrait paths,
and a call selects the proof at the end of the same path. A bound on a user associated type
exposes its projections through requirements and glue enums beside the trait protocol
(`drops/projected/associated.rs`). Where the type the bound is of is known, what it gives is
dropped as that type, and where it is an associated type of the crate's, as what that type's
bound fixes it to. A witness holds that glue for its impl's bounds (`Drop<Name><index>`,
`drops/projected/witnesses.rs`), and a trait's default reaches what its bounds on `Self` give
through an enum beside its protocol that calls the witness's `_dropBound<index><Name>`
(`drops/projected/defaults.rs`). A type's glue as a type is `drop_glue_type` (`drops/glues.rs`): a type
parameter's, the runtime's `NoGlue`, or a glue enum of the module. A `&mut` of an object of the
runtime's that is stored remains a `MutRef` whose writes the object takes in place
(`replace(with:)`, `swap(with:)`: a collection, a string, a box, an `Rc`, a cell and a lock, and
`std::mem` of them), as an assignment through one does; one used only for a call is `inout` like
every other passed mutable borrow. A temporary with glue is
held in an optional declared before the scope it names, whose code is a `do` that drops those
made so far as a panic unwinds; they are dropped in reverse once the scope ends, and a jump
out of it drops those of the scopes it leaves (`body/temporaries.rs`); one a `let` extends is
owned by the `let`'s scope from where it is made, one whose parts move out drops the rest part
by part under per-part live flags, including a lifetime-extended destructuring `let`, and those
of an `if` live through its `then` and are dropped before its `else`
(`body/branches.rs`). The glue-free temporary path is reached only after the caller tests the
type and sends every temporary with glue through that scoped ownership path. A named temporary's
IR scope is open while it is lowered, and a block-extended temporary is lowered while its `let`
initializer owns an open scope. A `super let` local dropped by a named temporary scope uses that
scope's optional holder and cleanup, while one extended to a block is owned by the enclosing block.
An `if let` chain and a match guard containing one lower as ordered pattern
tests and bindings; a failed test leaves the branch or arm before later tests run
(`body/patterns/matching.rs`). A local with glue declared without its value is an optional whose
flag starts false. A whole-value `ref mut` binding uses the same pattern-place path as a
destructured mutable binding, producing a `MutRef` while its initializer remains owned for the
binding's scope; meeting it in direct whole-binding lowering is an internal diagnostic. A deref pattern runs its `deref` once the
tests before it hold (`patterns/derefs.rs`). Deref patterns in an or-pattern run one alternative
at a time until one matches, returning that alternative's bindings through its staged result
(`patterns/alternatives.rs`). Rust accepts a slice rest only as `..` or a binding of `..`; any
other rest subpattern in the IR is an internal diagnostic (`patterns/slices.rs`). Patterns of the
standard library's hidden assertion kind compare the `StaticString` used by failed assertions
with the spelling of its variant (`body/adts/standard.rs`). A pattern may move a part with glue
from a local or an owned box, whose ownership is tracked; rustc rejects that move from a borrowed
or indexed place, so any other such place in the IR is an internal diagnostic
(`body/patterns/matching.rs`). A built-in dereference reaches the back end only for a reference,
box, or trait object; overloaded `Deref` and `DerefMut` have already become calls returning a
reference, and raw pointers are rejected before IR is built, so other read and write dereference
forms are internal diagnostics (`body/references.rs`). An assignment to a place
with glue drops what the place still holds, then writes it, which a destructor that panics
writes too as it unwinds, and the value made for it drops where a panic finds the place; a local or a part of one that moved out holds its value again once
written (`body/reassigned.rs`). A struct or enum whose `Drop` impl is handed a witness or a
layout keeps its destructor, a closure made where the value is from the proofs and layout site
the IR records there, which calls the impl's witness (`_destructor`, `drops/kept.rs`). A bound
by `FromStr`, `TryFrom` or `TryInto` hands the drop of the error it gives through its witness
(`_dropErr`, `_dropError`). Checked conversions from `char` to `u8`, `u16` and `usize` preserve
Rust's `TryFromCharError`, both directly and through a `TryFrom` witness. A trait's method handed
a temporary with glue that the selected implementation may keep is an error at its span.
A closure that owns a value with
glue, and a `dyn Fn…`, is the runtime's `Owning`, generic at what it takes and gives
(`lang/Owning.swift`: Swift does not compile a closure that throws `Panic` held as a value of a
generic type): its drop drops each capture it still holds, under a flag a move in its body
clears, and a call that consumes it drops what it still holds once the call ends
(`body/closures.rs`); a box of, or a reference to, a function coerced to a `dyn Fn…` wraps it in
one with nothing to drop. A boxed array coerced to a boxed slice keeps a view of its storage, and
the box's glue drops every element of that view (`body/coercions.rs`). A safe function coerced to an unsafe function
pointer keeps the same Swift function value, since unsafety constrains the Rust call site rather
than its representation. The resolver emits function-object coercions only for callable types and
the three function traits; violating either condition in the back end is internal. An `Rc<F>`
coerced to `Rc<dyn Fn…>` keeps the allocation and its counts, mapping its place to the `Owning`
the function object holds. A pinned box keeps the same `Owning` as its box. Dereferencing a box of a non-owning function
reads or writes its `Owning.function`; moving an owning closure from its box transfers the
whole `Owning` (`body/references.rs`). A type parameter bound by `Fn…` that may need
drop is an `Owning` too (`generics/callables.rs`), which the callee owns and drops, and so is one
whose item may observe a value of it as itself (`GenericParam::value_observed`, decided by the
driver): a parameter of a type, a trait or an impl, and a function's that it may give back to its
caller, through what it returns or anything else it is handed that names the parameter, or that it
bounds by a trait beside the function traits and the markers, as a value of the program's
instantiating it is read through the `Owning` and given back as itself. A method of an impl of a
trait decides as its trait's method does. A generic
type erases such a parameter from its Swift generic arguments and stores the located `Owning`
spelled by the bound, so its fields, methods, drop glue and witnesses all use one type. A call hands
a closure with glue as itself, and any other, or a borrow of one, as an `Owning` with nothing to
drop that calls it (`generics/handed.rs`). Where generic code calls through an `Fn` bound, an ordinary callable is
wrapped at that boundary to accept and ignore the two caller locations; a tracked callable keeps
them and observes the function-trait location. Clone and copy witnesses handed for the bound are
adapted to that same located wrapper. A borrow of a callable parameter already carrying
those locations is handed on without a second adaptation. The callee takes such a parameter, and one of its impl
or trait bound by `Fn…`, with the locations a call hands, so a value the caller holds without
them, or as a Swift function, crosses the call: an argument that holds one inside a tuple, an
array, an option, a result, a reference or a struct of the crate's without a destructor its type
keeps is rebuilt around the callee's form of it, and what the call gives back around the caller's
(`generics/crossed/`), as are a `ControlFlow`, a `Poll`, a `Bound` and a `MaybeUninit` of one; a
struct or an enum of the crate's that keeps its destructor keeps, made again, one that runs the
original's over a view of itself that crosses each field back as it is read and again as it is
written (`crossed/adts.rs`), and a parameter the type's own declaration takes as a function is
held alike on both sides; a lazy cell not yet made is made by forcing the original. An iterator of
the standard library's crosses as one of its class of the runtime's, its state kept: an owning
one's elements crossed, an adapter around a view of what it adapts whose items cross as they are
given, and its closures handed what they were written for crossed back, and one the runtime holds
as its `Iter` as such a view, an object of an iterator trait among them; one lent mutably is such
a crossing, whose state the original takes back as the call ends (`crossed/iterators.rs`,
`iter/Crossed*.swift`). One handed for a type parameter that the function, its impl or its trait
bounds as an iterator of what it holds otherwise (`I: Iterator<Item = F>`) is instead the runtime's
view of it, which steps the caller's iterator itself, by value, in place or through a view of a
place, and is given back as the caller's iterator (`Iter.uncrossed`), wherever a value names the
parameter: the call hands the view's witness of each of its bounds, `Iterator`,
`DoubleEndedIterator` and `ExactSizeIterator` through the iterator it crosses, `Clone` and
`Debug` by that iterator's own impls (`iter/CrossedWitnesses.swift`), `Default` as the view of a
new one the caller's impl makes, `AsRef<[T]>` as the elements the caller's impl views, each
crossed as the code handing the view registered (a vector's `IntoIter` and `Drain` and a slice's
`Iter` and `IterMut` view the elements they have left, a `Drain` as the any iterator Swift
holds it as, `iter/ElementsViewed.swift`),
`ToOwned` by the view's `Clone`, `Any` by the identity of the caller's type, and the conversions
and borrows of itself and `IntoIterator`, which every type or iterator has, as at any type
(`handed/iterated/standard.rs`); a marker has no witness, and no standard iterator meets another
trait. A trait of the crate's is the module's forwarder of views, each requirement the caller's
impl's, handed of a view the view itself where that impl's witness is instantiated at it, the
caller's iterator where it holds that as the caller does, and that iterator crossed to it
otherwise, a place of one written back as the call ends, and a `Self` it gives viewed as the view
it was handed, each inside the types a program value's forwarder crosses its value inside,
a function or a function object called through one of the other side's, and an iterator object
viewed (`forwarder/nested.rs`); each type parameter and associated type of the trait is what the
callee holds what the bound hands it or fixes it at as, a type that names the view held as the
view, crossed each way through the caller's and the impl's form of it, and the witness of each
bound the trait declares on one the witness the call hands for that bound at the callee's types,
the view's where the bound is of the view, or, where the call hands none, the one written at the
callee's form from the proof at the caller's types the bound's proof carries of it (`Proof::members`,
a function's `Clone` or `Copy` as a call hands it, the view's witness of a bound of the view), a
supertrait's forwarder taking the forwarder's own witness of the same bound
(`items/traits/forwarder/viewed.rs`, `handed/iterated/forwarded.rs`, `handed/iterated/witnessed.rs`).
A trait object of the crate's a requirement takes or gives naming the view crosses as the
module's crossed conformer of its trait, made inside the forwarder of the original and of a closure
crossing each value its methods take or give as the forwarder crosses it; the methods vacant in
the vtable of the object at the caller's types pick the conformer, and the witness of each bound of
their own of the others, at the original's form toward either side, is a generic of the forwarder
the code handing the view writes from the proofs the proof of the bound carries of each object its
trait's methods name (`Proof::objects`), a forwarder handing the forwarder of each supertrait of
the crate's the generics that stand for that one's; where the impl holds the type such a bound
bounds, its own iterator, otherwise than the caller, its witness is written at the impl's form as
at any iterator for the iterator traits, `IntoIterator` and the conversions and borrows of itself,
and is otherwise the caller's reached through the crossing the code handing the view registered
of the two forms, and of the iterator's elements: the runtime's `Converted…` of `Clone`, `Debug`,
`Default`, `ToOwned`, `Any` and `AsRef<[T]>` (`iter/ConvertedWitnesses.swift`) and, of a trait of
the crate's, the module's converted forwarder, each requirement the caller's impl's, the form it
takes and gives crossed, a parameter of the trait the impl holds otherwise, what the iterator
yields or a type holding it, at its form and crossed as the form is, by what the code handing the
view registers of each type a bound of an object's method names so (`object_bound_members`), and
each supertrait's witness the one at the form. The impl proving such a bound may hold the
iterator, or a type the bound names, as a form of its own, neither the caller's nor the giving
impl's: an impl over every iterator holds it as its view, of the item its bound names, and one
over the standard library's iterator as that iterator; the code handing the view then registers
what crosses the caller's form to and from the proving impl's, for each bound the proof of the
object's methods carries and for the objects of each supertrait of the crate's, whose impl's own
type crosses to and from the caller's as the bound's impl's does (`crossed/views/objects.rs`,
`objects/conversions.rs`). A forwarder, of views or converted, crosses a value between two forms
on the callee's side through what the caller holds it as, a generic of the forwarder
(`Caller_<name>`, `CrossedViews.converted(_:via:as:)`), so every registration is keyed by the
caller's type and one form, and two calls whose callers hold a value as different types, as a
closure that owns nothing and one that owns a value with glue, never share one, however their
calls interleave. Each pair of forms a converted forwarder
crosses is proved as its witness is written to be one type, or two the code handing the view
registered the crossing of each way, and a witness written before the code registers, as a trait
object's impl's is, once it has; any other is a defect of the compiler reported as one
(`crossed/views/recorded.rs`). Toward the impl, a
bound of the view the call hands no witness of is written as any such bound is, from what its
proof carries of its members and objects, the view's forwarder crossing what the bound names
beside the view, and the glue of what a method's own bound gives of the view or of the impl's own
iterator is the glue of what that side holds the item as (`handed/iterated/objects/sides.rs`)
(`forwarder/converted.rs`, `handed/iterated/converted.rs`) (`forwarder/viewed/objects.rs`,
`handed/iterated/objects.rs`). What views a new iterator of the caller's, and crosses one
to such an impl, or a type the bound names otherwise, and back, the code handing the view
registers by the two types it crosses between (`crossed/views.rs`, `iter/CrossedViews.swift`),
and its glue, an impl's
witness is instantiated at the view, and an inherent impl's function is named at its type as the callee holds
it (`handed/iterated.rs`, `crossed/stand_ins.rs`). A parameter of generic code instantiated at a
type whose impl of one of its bounds is instantiated so is held as that impl holds its `Self`,
handed the glue of that (`handed/selves.rs`), where a projection that type names, of what one of
the impl's bounds gives, is the type the impl the call selects for that bound gives, and its glue
the associated type's of the witness the impl's witness is instantiated at for it, and an object made of such an impl holds its value
crossed so too. A call of such an impl's method crosses what its types name of an associated
type of the crate's, as a field of `Packed<I, C>` holds `C::Elem`, as the type the impl of the
crate's the call's proof selects gives (`selected_normalized`, `handed/selves.rs`). A box of a function, as a `dyn Fn` is held, crosses as the function; a
lock's poison and a failed send are made again around what they hold crossed; a join handle is a
handle of the same thread whose join crosses what the thread gives; and a channel's end is a view
of the caller's, which shares its counts and crosses each message back as it is sent and each it
receives (`crossed/standard.rs`, `sync/mpsc/ChannelEnd.swift`), as is a heap's guard, which
reads the caller's greatest crossed and writes it crossed back. A `dyn Future` crosses as a
future that polls the original and crosses what it gives (`future/FutureCrossed.swift`). An
object of a trait of the crate's crosses as the module's conformer of the trait's object
protocol (`_CrossedObject<index>`, `items/objects/declaration/crossed.rs`), generic at the types
the object fixes on the side it reaches and on the original's, which holds the original and a
closure crossing each value a requirement takes or gives that names one of them: each
requirement, its supertraits' of the crate's and `Iterator`'s too, calls the original's with what
it takes crossed back and crosses what it gives, a place handed `inout` crossed back as the call
ends however it ends, and its drop is the original's (`crossed/objects.rs`). The runtime's
object of a supertrait of the standard library's it gives, and such an object handed on its own,
crosses as one of what reaches the value crossed each way (`lang/DynCrossed.swift`). A method with
bounds of its own is handed their witnesses, and the glue of what they give, at the side's types,
which the original's takes at its own: the conformer is generic at those too, tied to the
original's members as the requirement ties its own to the side's (`crossed/bounded.rs`), and the
crossing site writes them from the proofs of the method's bounds at the object, which the driver
makes of each object a body's values hold (`Body::objects`), found by the object at the caller's
types with each part a standard iterator's type names again that has no glue left out, as the
driver names what an iterator owns only where it has glue (`objects/proved.rs`): toward the callee what a call of the
method there hands, toward the caller what a call of generic code hands for a bound of the same
type. Where both sides write each member of the object alike, the object crosses as itself and
its methods are handed the witnesses their callers hand. Where a bound is a `Clone` or a `Copy`
of a closure the caller holds as an `Owning`, which the body that made the object cannot prove,
the slot is the runtime's `OwningClone` or `OwningCopy` (`crossed/remade.rs`). Where a bound does
not hold at the object, the method's entry in the vtable is vacant and
the conformer's requirement unreachable, so the module declares a conformer per trait and set of
vacant methods, and one per trait whose methods adapt the witnesses their callers hand them
instead, which a forwarding enum crosses an object by, by Swift's cast or by recasters. A trait whose own bound by a function trait erases a parameter takes it, in its
protocol and its objects' alike, as the `Owning` or function the bound spells out, whatever the
object fixes it at, and a call through such an object is a call of the object's witness, handed
what a call through a bound hands (`declaration/erased.rs`). Each conformer holds such a
parameter as that form, as the impl's bounds give it. A supertrait of the standard library's
whose object names such a parameter is viewed in two forms: at the types the object fixes, which
an upcast, a call of the supertrait's methods and generic code bound by it at those types take,
and as the trait's protocol writes it (`Erased<Bound>`), which the object's witness of the trait
gives; a conformer gives both of the value, and a crossed one gives the original's second form as
itself (`ViewForm`, `objects/viewed.rs`). An object made of a value whose impl
takes a parameter as a function is made at the impl's types, each type it fixes what the impl
declares or, of a supertrait, what the impl of the supertrait the proof carries gives where its
`Self` and arguments are the impl's, or what the trait's declaration fixes where no proof carries
that impl, as `trait Op: Fn(u8) -> u8` fixes `Output` (`made/members.rs`), of the value crossed to the impl (a
copy where it is lent shared, a view of its place where the object owns it or lends it
mutably), and crosses back to its maker's as an object given back does (`crossed/made.rs`), an
object of the standard library's as one generic code gives back crosses. A method that takes
the box is handed a box of what the view reads, which the call consumes with the object. A
projection is the associated type of the witness the caller hands,
of the caller's types, so a value of one is the same on both sides and crosses as itself. A value
of an associated type generic over parameters of its own, which no protocol declares, is `Any`
where generic code holds it, in a protocol's requirement and where a bound in scope proves its
trait: the impl's witness gives its glue and the witness of each of its bounds at the type's
arguments, generic at them, their glue and the witnesses of the bounds the type declares of
them, which name the trait's parameters as each side names them (the protocol its associated
types, the impl what it gives the trait, an enum the impl's witness's), and the kind of each
layout the impl's proofs need of them, which the use hands (`Required<index>`), and an enum beside the
protocol forwards to it (`traits/erased_associated/`). For a trait of the standard library's the
enum is the runtime's erased witness of it (`Erased<Trait>` of `<Trait>Witness`,
`lang/erased/`), declaring each associated type of the protocol as the bound fixes it and `Any`
otherwise, and each supertrait's witness the runtime names as the runtime's enum generic at it
(`erasures.rs`); for one of the crate's it conforms to the trait's protocol itself, each
requirement opening the impl's witness and calling its own, values read back part by part, a
function through a closure, and each witness the protocol names, of a supertrait or of a bound of
an associated type, is an enum beside it, generic as it is, that opens the impl's witness and
reaches the one that names (`forwarded/`). A requirement whose where-clause fixes what a witness
it is handed gives by the protocol's associated types hands the impl's an adapter of that witness
beside the enum, generic at the witness and at the opened witness's types: the runtime's erased
witness of a trait of the standard library's, whose `erased` is the witness handed, or an enum of
the crate's trait's protocol that forwards to it, and the runtime's `RecastGlue` of glue
(`forwarded/adapters/`); glue of what an adapted witness gives is handed as itself where the
adapter gives what the witness does, and as `RecastGlue` at what a clause fixes. A struct or an enum of the crate's a requirement takes or gives is made
again of each field recast, of the variant it is, by a function of the type's declared beside the
enum, generic at what each of its parameters is on either side and handed what makes one of the
other, and back where it holds one that keeps its destructor, which calls itself where the type
holds itself (`forwarded/adts/`), generic at each projection it holds after its parameters and at
nothing of a constant, a projection of an associated type through the witness of its bound being
the opened witness's on the impl's side (`leaves.rs`); one that keeps its destructor keeps, made again, one that runs
the original's over a view of itself that makes each field back as it is read and again as it is
written (`adts/kept.rs`), and a trait object of the crate's crosses as the module's crossed
conformer of its trait, each value its methods take or give made the other side's as the enum
makes any (`adts/objects.rs`); a method of it with bounds of its own hands the original's an
adapter of each witness its caller hands it, at the original's members, which Swift casts each
value of as an adapter of a requirement's witness does (`forwarded/adapters/`), so the method
is reachable wherever its caller proves its bounds, as the vtable of the object at the types Rust
runs it at has it. Where Swift's cast makes no value of a member as one side holds it one of the
other's, as a member that holds the associated type inside a vector, an option, a box, an array,
a result or a type of the crate's, the conformer is generic at a recaster of each member too
(`items/recasters.rs`, `Recasters.swift`), which the crossing site writes of the two forms: the
runtime's of each type that holds a value, made around the recaster of what it holds, a cast
where Swift's makes each the other, and a recaster of a type of the crate's declared beside the
enum, generic at the recaster of each of its parameters, that calls the type's function each way
(`adts/recasting.rs`). Each adapter then reads every value through the recaster of what its
clauses fix, the runtime's `Recasting<Trait>` of a trait of the standard library's, that of
`DoubleEndedIterator` or `ExactSizeIterator` generic at a recaster of the items of its impl of
`Iterator` too, which a clause fixes as `Bound0.Item` (`Erasure::held`), an enum of a crate's
trait's protocol generic at a recaster of each associated type fixed, which makes the opened witness's its own, and `RecastGlueThrough` of glue; what a
clause fixes at a type of the crate's holding a member is made by that type's recaster, declared
beside the conformer with the type's function, and the adapters such an enum's own requirements
hand read each value through its recaster composed with the cast of the opened witness's
(`ComposedRecaster`), where Swift's cast does not make every fixed type the other side's. A type of
the crate's that holds such an object is made by a function handed, beside its closures, a
recaster of each parameter, which makes the parameter either way and gives the conformer of the
object its members' recasters, and its callers hand it the recaster of what each parameter is on
either side. A `&mut` such a conformer or a forwarding enum's requirement is handed at a type no
cast makes the other side's, whose borrow ends with the call, is read out made the other side's
and written back as the call ends, however it ends, so what the callee changes in place, as a
vector it pushes to, which the recast makes a new value of, is the caller's as Rust leaves the
place, a panic's unwinding included (`crossed/method.rs`, `forwarded/functions.rs`, the runtime's
`MutRef.lent`). One whose borrow outlives the call is a view of the place, and a value in a place,
which a `&mut` a requirement or a crossed conformer's method takes or gives refers to, as
vectors nested in a vector, is made with each vector, deque or box it holds a view of the other
side's, each of whose changes is made that one's too, in place, and which crosses back as that one
(`Crossing::Placed` in `items/recast/`, `adts/objects.rs`, the runtime's `Placing.swift`): a vector the caller pushes to through a `&mut` the impl gives back, of what it
was handed or of its own, is the one both hold, as Rust's `&mut` is one place. A `&mut` of a
vector, a deque, a box or a slice that generic code keeps, as what it gives back holds it, crosses
the same way, a view of the place rather than a copy taken back as the call ends
(`generics/handed.rs`, `crossed/placed.rs`). A bound by
an iterator trait, `Extend`, `FromIterator`, `Sum` or `Product` is the runtime's erased witness,
which forwards to the impl's where the bound fixes the items, as the impl's are then the same
type, and, where it leaves them open, to the impl's read at the `Any` that holds them
(`RecastItems`, `docs/swift-runtime.md`); every bound of one type by an iterator trait whose
witness names its impl of `Iterator` names one erased iterator, the enum of its bound by
`Iterator` or one beside the protocol that reaches the impl's through the first such bound's
witness, as generic code bound by two of them asks that they agree. An associated type of such a
bound the bound leaves open, `<C::Span<V> as Described>::Part`, is `Any` too, and its glue and
witnesses are read through the enum the body's proof of the bound gives (`Body::erased`,
`witnesses/associated/projections.rs`). An impl's member that meets a requirement reads such a value back as the impl's
type, inside an option, an array, a tuple, a vector, a deque, a box, a result or a `&mut` too,
and a place the requirement takes `inout` as a variable of the impl's type written back however
the call ends (`items/recast/`); a place an impl's method takes is its requirement's at the
impl's types (`adapted/mod.rs`'s `place_at_impl`). A call that knows the impl, by the proof of
the callee's bound, hands such a value as itself and reads back what the callee gives
(`crossed/erased.rs`), and generic code whose type parameter is held as an impl's `Self` holds a
projection of one as `Any`, dropped by the enum's glue (`handed/selves.rs`). A constant of such a
type's own is a placeholder kind its requirements and enums are generic at after the glue of its
type parameters (`ConstValue`, handed as a metatype), which a projection gives as the kind of the
constant it names and the impl's member reads its own constant from. A place the callee takes `inout` is handed a temporary of
its form, crossed back to the place on every exit from the call (`crossed/inout.rs`); a box of a function is the
box, which takes in place what the callee wrote (`Owning.assign`). A struct or an enum of the
crate's met again inside itself crosses through a local function of its own that calls itself
where it recurs (`crossed/adts.rs`). A range of values, a cursor, a `Take`, a `Chain`, a
`BufReader`, a writer, `Read`'s iterators, a cell's or a lock's guard, a set of either kind and a
heap are made again around what they hold crossed, and one that reaches what it holds through
closures reaches it through the crossing each way (`crossed/adapters.rs`, `io/IoCrossed.swift`);
a writer lent mutably is a view of the caller's that shares its buffer, a mutable slice handed
`inout` a view of the caller's elements, and a `&mut` of a vector, a deque or a box of anything
but a callable, which is the object, a view of the other side's whose every change is made that
one's too (`crossed/placed.rs`, the runtime's `Placing.swift`). Each object of the runtime's an
element holds is a view of its own: a vector, a deque or a box, a map or a set (`HashMapPlaced.swift`,
`BTreeMapPlaced.swift`), whose keys, which nothing changes in place, are made each way, a box of an
object of a trait of the crate's, which holds the crossed conformer of it, and each such object in
a struct or an enum of the crate's, a tuple, an array, an option or a result, made again around
them (`Crossing::Placed` in `crossed/adts.rs`); a place of a `&mut` crossed as a `MutRef` reads
its value so. An object of the runtime's in a standard type made again around what it holds, a
list or a heap, crosses in no shape written yet. A crossed conformer crossed back to its
original's side is the object it holds (the runtime's `CrossedObject.made`), so an object a view
holds is the one it was however often its changes are made its source's. A collection lent mutably, or a map's or a tree's entry
handed, is a copy the original takes back as the call ends (a tree's entry at the same pair or edge
of its copy), and an entry or a heap's guard given back of a copy is the entry of the same bucket,
pair or edge, or the guard, of the caller's (`crossed/lent.rs`, `HashMapLent.swift`,
`BTreeEntryLent.swift`, `MapsLent.swift`). A map whose keys hold such a closure, through a type of
the crate's with its own `Hash`, `Eq` or `Ord`, crosses its keys with its values, lent, handed or
given back: the copy hashes and compares each key crossed back, so the keys' impls run as often
and in the order the original's would, and the original takes back keys and values in the layout
the code left them (`KeyedLent.swift`).
A value of a type of the program's that implements the function trait a parameter is erased by
crosses as the `Owning` that calls the impl's `call`, `call_mut` or `call_once` on the place
that holds the value, by the proofs the call hands, or a construction of a type that declares the
bound, which carries the proofs of its type's bounds (`generics/programs.rs`,
`lang/OwningProgram.swift`); a read of its field gives back the value, and a write of a part of it
writes the value's place. Moved in, it owns and drops the value unless a call by `FnOnce`
took it; lent, it calls through the caller's place; given back, it is the value again. Each other
bound of the parameter is the value's own impl read through what holds it, the `Owning`, which
conforms to the runtime's `ProgramHolder` (`generics/program_witnesses.rs`,
`lang/OwningProgram*.swift`): a value of `Self` is read as the value, a `&mut` of one is the place
the holder holds it in, and a `Self` given back is the function made of it as the holder was. The
runtime has such a witness of each trait of the standard library's a bound names beside a function
trait: the formatting traits, the comparisons, `Ord` as its impl writes `max`, `min` and `clamp` or
not, `Hash` and `Hasher`, the io traits, the iterator traits, the conversions, the views, the
operators, `Future`, `ToOwned`, the `?` traits, `Error`, `ToString`, `Any` and the rest
(`ProgramName`). A trait that takes or gives the value's own type reads it through what holds it
too: an operator's right-hand side and output by a side (`ProgramSide`), an owned form, a view, a
deref or an index of itself, an index by it, an iterator of values of its type, a sum, a product,
a gathering or an extend by them, and the standard library's `Borrow`, `BorrowMut`, `From` and
`Into` of every type at itself, which give what holds it; a requirement of a trait of the crate's
takes and gives it as itself or in an `Option`. A trait that makes a new value, `Default`, `From`, `TryFrom`,
`FromStr`, `FromIterator`, `Sum`, `Product` and the `?` traits, makes the function of it by a maker:
one the module declares for the type (`ProgramMade…`), or, where the type names a parameter of the
code that hands it, which no declaration of the module can name, one that code registers as it
hands it (`ProgramMakers`, `ProgramRegistered`). A trait of the crate's is read by a forwarder the
module declares the first time it needs one for the members of its protocol that are the value's
type, generic at the impl's witness, the holder and a maker where it makes values
(`items/traits/forwarder.rs`), and a clone is the function of a clone of the value, cloned at the
location generic code clones at. Refused are a trait that names the value's type inside another
type than an `Option`, as `Vec<Self>`, an `IntoIterator` of values of its own type, and an iterator
of values of its own type whose impl writes a member of `Iterator` beside `next` and `size_hint`.
Where both are `Owning`, the new one is the old one's `adapted`, which drops it and whose clone
or copy is made of the old one's. A value that takes the locations a call hands, handed to the
standard library, is handed the line of the method of the function trait the library calls it
through, which a function reads. Iterator `map` also hands a tracked closure the exact call line
inside core recorded by the location oracle. Other unmodeled library calls use
`Location.libraryCall`. Every callable type parameter is therefore erased
before its body is lowered; a call of an unerased type parameter is an internal diagnostic. A
closure whose clone copies what it holds is an
`Owning` too, made by a local function of its captures, which its clone (`OwningClone`) calls
with their clones and a copy of it with them as they are (`body/closures/remade.rs`); a copy of a
tuple, an array, an option, a result, a struct or an enum that holds one is built again around a
copy of each (`body/closures/copies.rs`), and a part of a type `Copy` through a bound in scope is
copied by the witness of that bound (`CopyWitness.copy`), which the runtime's `OwningCopy` makes
again for such a closure. A `Copy` witness for a struct, enum, or standard wrapper recursively
copies its fields through their witnesses, so a self-copying closure gets independent state. A tuple
capture is cloned field by field, dropping earlier clones if a later field's clone panics. A tuple's
`Clone` witness pairs each field witness with its drop glue, and the runtime drops completed
clones last first if a later field panics (`witnesses/standard.rs`); a call reads the closure in
its place. An iterator of the standard library's holds one it
is handed (`Iter.holding`) and drops it after what it adapts, as Rust's adapters do, and a
consumer or a sort drops it once it ends (`calls/iterators/owning.rs`); a method of an option, a
result or a `bool`, which takes its closures by value, drops one as the call of it ends, or as
the method returns where it never calls it, as do a result's `map_or_else`, `unwrap_or_else` and
`inspect`, `Ref::map` and `Ordering::then_with`, and one a result's `is_ok_and`, `is_err_and` or
`map_or` never calls drops before the half of the result it discards, as Rust drops its
parameters last to first (`calls/library/called.rs`, `calls/discarded/library.rs`). Vector methods, collection `retain` methods, map
entry methods, cell projections and replacements, condition-variable predicates and thread-local
cell callbacks likewise drop an owning closure once the call returns or panics. An option's or result's eager fallback, or the half
of a result it discards, is dropped after what it gives back is made, and if that drop panics,
what it gives back is leaked, as Rust's return value is. `iter::repeat` and `iter::repeat_n` are
handed the drop of the value they repeat, which the iterator drops as it drops, and `repeat_n`
at once where it repeats it no times (`calls/iterators/sources.rs`). Mutable option and result methods lend a runtime
object as that object and a value-like payload as a `MutRef`; `iter_mut`, `as_mut`, insertion,
and `as_deref_mut` therefore write through the original variant. A custom `DerefMut` is called
through its selected witness with the payload's place. Operands evaluated
before one that leaves early are held in optionals. A jump or panic drops those operands before
the scoped temporaries made while evaluating the later operand. Their storage is declared before
lowering the later operand, so cleanup generated inside a nested expression reaches it. An operand live across a
suspension is lifted in that holder, whose active unwind handler drops it when the future is
cancelled (`body/operands.rs`). A value
the standard library takes as `impl RangeBounds` that is no range of the runtime's is its
`RangeView`, asked its ends as Rust's are and dropped once they are checked, as `slice::range`
drops what it takes (`ops/RangeView.swift`). A vector splice checks its range, then makes its
replacements an iterator, which the `Splice`'s drop puts in as Rust's does: into the places
left, then into as many more as the iterator's hint says are left, reserved as `move_tail`
reserves them, then the rest gathered; past the end by `extend` (`calls/vecs/spliced.rs`,
`vec/Splice.swift`). Vector, deque and text drains and vector splices consume that same view, so crate-defined and generically bounded ranges use their selected
witness. A resolved call reaching any of those operations without runtime slice bounds is an
internal IR error. Every resolved `RangeBounds` trait method is dispatched through its witness.
A standard `From` of a value as itself is the value, and as a box, an `Rc`, a cell, a lock, an
option or a poll of it is the runtime's of it; a boxed or shared slice is one of the elements a
vector, an array or a boxed slice gives up, and boxed or shared text of the text a borrow, a
string or a box holds (`calls/numbers/held.rs`). One that clones what a slice or an array
borrows, or a `Cow` of one, clones each element by the `Clone` the impl's proof nests, as
`to_vec`, `clone_from_ref` and `from_iter_exact` call it, each at its own location
(`calls/numbers/cloned.rs`); an array of a tuple and back moves the parts, and a borrow of an
option is the option's `as_ref` or `as_mut` (`calls/numbers/shaped.rs`). A mutable view of a
`&mut` is its referent's `AsMut`, or for `BorrowMut` the reference itself (`calls/views.rs`).
A box of an iterator of the crate's is the runtime's `Boxed`, which forwards what Rust's
`impl Iterator for Box<I>` forwards and takes the defaults over its `next` for the rest.
Standard numeric `TryFrom` and `TryInto` calls are normalized to integer, character or
`NonZero` conversions before Swift lowering. One of the impl of every type by its `Into` of
another operand is that impl's witness (`TryFromByInto`, `calls/traits/conversions.rs`).
B-tree ranges read both ends from the view and drop it before checking or searching,
including when reading an end panics. Bounds of a type different from the stored key search the
same tree shape after each stored key is viewed through its selected `Borrow` witness. A range's
`contains` compares an end to its item
and its item to an end through the two selected `PartialOrd` witnesses, including when those
types differ. A crate impl that writes `contains` dispatches to
that method with the same comparison witnesses the default receives. An adapter Rust's `Clone` clones the closure of
keeps a closure its clone makes again as its `Owning`, so its clone makes the closure again too. A function of the crate's taken as a value is
the function, a method of a trait the member of the witness its proof selects
(`calls/functions/`), and a constructor a closure that builds the variant (`body/adts.rs`). Every function and closure throws a `Panic`, and integer arithmetic that Rust checks is the runtime's `Integer<T>`.
Stateless standard functions, including `std::process::id`, lower through their library item to
the matching runtime namespace; the same call is used inside a reified function value.
`std::hint::spin_loop` lowers to Swift's unit expression because Rust gives the processor hint
no semantic effect.
Patterns of tagged standard enums test the runtime enum's case property and read its payload
property after it matches; this includes `Poisoned` and `WouldBlock` of `TryLockError`.
An async block or `async fn` is a generated final subclass of the runtime's `Future`
(`body/suspend.rs`), with its captures, the flags of what it owns and its saved locals as
fields, and an overridden `step` that saves the poll's resumption in a field of its own and
switches on its numeric state. A body of the main actor's runs its steps there: its methods are
the main actor's, and `step` reaches them through the runtime's `OnMainActor`. The body lowers as any does, with a `Suspend` where it yields,
and is split there into private methods (`body/resume/`). The resolver nests every `Yield`
inside a coroutine closure, whose lowering enables suspension; a `Yield` outside that scope is
an internal diagnostic. A suspension records the method the
next poll runs, what follows a construct that holds one is another private method, a loop that
holds one runs its iterations without recursing, and a `do` that holds one
runs its body and its catch as functions every step inside it enters again, so the drop of a
suspended future (`Panic.droppedFuture`) unwinds through the scopes it stopped in, their
`catch` handing on a destructor's panic (`Panics.unwound`). A temporary with glue uses the same
optional holder as it does in a synchronous body; that holder and its live flag are lifted when
the temporary survives a suspension. A local one method binds and another
reads is an optional field every read unwraps, or a `Place` where a closure names it, so both
reach one place (`resume/lifted.rs`). Its every read is renamed to the field, which is exact only
where one binding has that name, so a saved name bound twice is an internal error. A future of the
crate's is polled in place through its `FutureWitness` (`calls/futures.rs`); the call argument's
type determines every reborrow layer in the receiver's place, and a direct runtime poll reads
through a `MutRef` only when the mutable-reference representation made one. In particular,
`Pin::as_mut` of a pinned box names the box's value with such a reference even when that value is
a runtime future object. A `dyn Future` is the
runtime's future of what it gives, a box of the crate's future coerced to one boxed again around
the runtime's `Future.polling` of it; a mutable reference unsized to `dyn Future` is a non-owning
runtime future that polls the value in its original place, and an `Rc` of one keeps its allocation
and counts, its object the runtime's `Future.placing`, which polls the value in its place there
and drops it with the allocation, and an `Rc` of a `RefCell` of one the cell's borrows too
(`body/coercions.rs`). A `Weak<dyn Future>` and `Weak<dyn Fn>` preserve the same weak allocation
while adapting the upgraded value to the trait object.
A numeric type's method is the member of the runtime's `Integer<T>` or `Floating<T>` that Rust's
name is in camel case (`calls/numbers.rs`), and a float's math that Rust asks the C library for
is the runtime's port of Rust's own `libm`, through `RustFloat` (`num/float/Libm.swift`,
`num/libm/`), the same on every platform, which `pixi run test:float-swift` holds to the
toolchain's. A
function pointer is the runtime's `FnPointer`: its function beside the address Rust compares and
casts it by, made where a function item or a closure is made a pointer, at the address the
runtime's `FnAddresses` keeps for that function at its type arguments, so a function made a
pointer twice is one pointer however generic code holds it, as Swift wraps a function value anew
in a thunk wherever generic code takes it (`body/coercions/pointers.rs`). A cast to an integer,
equality, `ptr::fn_addr_eq` and generic code's `PartialEq` (`FnPointerEq`) read that address, a
cast truncating it to the destination width as Rust does (`body/casts.rs`). The standard
library's callable parameters and generic code bounded by a function trait are handed the
function; generic code gives back the pointer it was lent, by the address recorded against what
it holds (`generics/crossed/pointers.rs`), and a box or an assertion of a pointer is an `Owning`
holding the address beside the function (`runtime/owning.rs`). A
literal reaches the back end only after the resolver has paired its kind with its rustc scalar
type; a mismatched integer, Boolean, character or float literal is an internal diagnostic
(`body/literals.rs`). A raw operator expression likewise reaches primitive lowering only for a
combination rustc accepts; custom and represented standard types reach their selected witness or
dedicated lowering, so the remaining operator/type fallbacks are internal diagnostics
(`body/operators.rs`). A
`NonZero` is the integer it holds, in both back ends, and its methods the integer's
(`rydshift_ir`'s `std_item/non_zero.rs`, `calls/non_zero.rs`). Through a bound, its `|` and `|=`
are the integer's witnesses, and its `-` the runtime's `Integer<T>.NonZeroNeg`, which checks at
the line of `NonZero`'s impl, as that impl tracks no caller. A `Wrapping` or a `Saturating` is
the integer it holds too: built, read at `.0`, written there and matched as the integer itself,
written, compared, hashed and defaulted by the integer's witnesses, its operators the runtime's
`Wrapping<T>` and `Saturating<T>` (`num/integer/Wrapping.swift`, `Saturating.swift`), whose `/`
and `%` panic at the line of their impl, and `Saturating`'s own methods the integer's methods
its impl calls (`rydshift_ir`'s `std_item/saturating.rs`); TypeScript refuses both for now.
A span or a point of time is a value of the runtime's (`RustDuration`, `Instant`, `SystemTime`),
made by its statics and asked by its methods (`calls/time.rs`), and an operator of one is its
witness's (`witnesses/operators.rs`), a compound assignment what the operator gives, as Rust's
impls assign it.
A program that aborts on a panic is printed through `swift/abort/`: its runtime throws nothing
but a future's cancellation (`docs/swift-runtime.md`), so each `try` of a panic goes (a `try`
says what it covers, `Thrown`: a panic, the cancellation a resumption's reads and a machine's
state methods throw, or the platform's error), a function or a closure that throws only a panic
throws nothing (`Throws`), and a function type does too but one that takes a resumption; a
`catch` of what can then throw nothing goes, a `throw` with nothing left to throw out of ends the
process, and a `let` only a `catch` taken out read binds `_`. The conformance suite checks every
fixture module so (`fixtures`' `abort` strategy) and runs `fixtures_abort`'s binaries.
`UnwindSafe` and `RefUnwindSafe` are marker bounds and hand Swift no witness. An
`AssertUnwindSafe<T>` is the runtime's one-field value: dereferencing and calling it reach its
field, and its runtime witnesses forward `Debug`, `Default`, `Deref`, `DerefMut` and `Future`
to that field. An asserted function or closure is instead an `Owning` generic at its arguments
and result, with `Deref` and `DerefMut` witnesses of the same shape; the typed-throwing function
stays in the class's property rather than becoming a generic argument, which Swift 6.4 cannot
compile. Reading `.0` keeps that wrapper for a closure with drop glue and reads its `function`
otherwise. A mutable projection of a plain function reads the property and replaces the whole
`Owning` with one whose drop is nil, so assigning through `.0` or `DerefMut` replaces only that
place. Its ordinary field glue drops what it holds.
A local is a Swift variable where Rust changes it as itself (`assigned.rs`). A binary's root
file declares the program's `@main` (`entry.rs`), which runs `main` through the runtime's
`Process` and ends the process by what it gives, as Rust's `Termination` impls do. An inherent
impl of a dependency generates only the functions the package reaches of it. Threads are
Swift's own (`capabilities.rs` expresses `Need::Threads`): `std::thread` is the runtime's
`Threads`, its handles, scopes and builders (`calls/threads.rs`, `types/threads.rs`), a
thread's closure, or a scope's, the `Owning` it is where it owns a value with glue, which the
runtime drops once it returns, and handed the glue of what it gives, which the runtime runs
where nothing joins it, or its panic's payload, and the `io::Error` a builder's spawn gives
where the system refuses the thread the runtime's `IoError` of its code, written as Rust's
`Repr` writes one (`io/IoError.swift`). It also holds a kind, a simple message as
`available_parallelism` gives one (`thread/Parallelism.swift`), or an owned `dyn Error`; its
constructors, inspection, formatting, source and conversion from `ErrorKind` are Rust's. A
handle of standard output or standard error holds nothing, and its lock is the stream's
reentrant monitor, taken where `lock` is called and released as the lock is dropped, so another
thread's `print!` waits for it as Rust's does; `io::Write`'s `write`, `write_fmt`, `write_all`
and `flush` on either write as `print!` does and give the stream's refusal back as its `IoError`
(`io/Streams.swift`). Any other writer goes through an `IoWriteWitness`, whose protocol extension
is Rust's `write_all` and `write_fmt`: a crate's impl, the runtime's `VecWrite`, `VecDequeWrite`, `SliceWrite`
(a `&mut [u8]`, which each write leaves to what it did not fill), `StdoutWrite` and
`StderrWrite`, `MutRefIoWrite` and `BoxIoWrite` for what a borrow or a box holds, and
`DynIoWrite.Write` for a `dyn Write` (`io/Write.swift`, `io/DynIoWrite.swift`). A `BufWriter`
and a `LineWriter` are made with the witness of the writer they wrap and keep its functions, which
their writes and their drop reach it by, so the drop flushes through it unless that writer panicked
(`io/BufWriter.swift`, `io/LineWriter.swift`); a `BufReader` reads through the witnesses of what it
wraps (`io/BufReader.swift`). An address is the runtime's: `Ipv4Addr` and `Ipv6Addr` hold their bits as a `UInt32` and a
`UInt128`, `IpAddr` and `SocketAddr` are enums of what they may hold, and a socket address is set
through the `MutRef` that borrows it; each parses as `core::net`'s parser reads and hashes the
bytes Rust's `Hash` writes (`net/`). A `Cow`, of `str` as
of anything else, is the runtime's enum of what it borrows and what owns one, which it borrows
through the `ToOwned` witness (`Str.ToOwned` for text); a `Cow` of `str` compares with text of
another type through `CowText` (`borrow/Cow.swift`).
The
error a thread gives is what `thread::spawn` panics
with as Rust's `expect` does; an atomic of a `bool` or an integer, of 128 bits too, is the
runtime's `RustAtomic` over the `Synchronization` module's, and a bound by `AtomicPrimitive`
Swift's requirement that the type is a `RustAtomicValue` (`witnesses/atomics.rs`); once a thread
has started, every `MutSlice` reads and writes its elements under one lock
(`slice/SharedElements.swift`), as threads may be lent disjoint parts of one vector and a
Swift array is not written from two at once; a `thread_local!` is a static of the runtime's
`LocalKey` over its initializer and, where its value has glue, that glue (`items/constants.rs`),
a `const { .. }` one's made for a `set` to replace and drop rather than stand in for:
each thread drops its values as it exits, the last made first and those a destructor makes too,
before its join returns, and the thread that ends the process drops its own as the C library's
`exit` does (`ThreadState` in `thread/RustThread.swift`), a key whose value is dropped giving no
value from then on; `catch_unwind`, `resume_unwind`, `panic_any` and the panic hook are the
runtime's (`calls/unwind.rs`), a payload of `panic_any` the `DynAny` of a box that owns the
value, dropped where Rust drops its `Box<dyn Any + Send>`; a panic reports where Rust does
(`docs/panic-locations.md`). Code of the main actor's
starts threads as any code does. Its islands are native (`island/`): rustc compiles the crate for the machine the program is built on, a Mac or a Linux machine on x86_64 or aarch64 (`island/native.rs`), as a static
library, a library's `<crate>.island.a` beside its root file and a binary's
`bin/<name>.island.a`, which holds its library's and its dependencies' island functions too;
generated code calls each export through the C ABI. Each crate whose code calls into an
island has a C module, `RydshiftIsland_<module>`, in `<crate>.island/` beside its root file
(`island/header.rs`: a module map that links the libraries of the system rustc links a static
library with, and a header that binds each export's C name to its symbol, which Mach-O spells
with an underscore and ELF without), which the file imports. A value that is one value of the machine crosses as
its C type, and a slice of them or a `&str`, where every value of the function crosses as
itself, as where its elements start and how many there are: the island borrows them where the
program holds them, and changes a `&mut [T]`'s in place (`island/binding/slices.rs`, the
runtime's `Island.lendSlice` and its kin). Anything more crosses through the byte codec
(`island/binding.rs`, `island/wire.rs`, the codec of each struct and enum that crosses its
`_islandCodec()`); a type whose values stay in the island is a struct of its `IslandHandle`, whose glue releases it through its drop
export. A built island is checked by its archive's symbol table, a BSD one on a Mac and a GNU one on
Linux (`island/archive.rs`, `island/check.rs`), and the conformance check links the archive of each program it compiles
(`conformance/islands.rs`).
Rust's five `FpCategory` cases are represented by their variant names; `f32::classify` and
`f64::classify` map Swift's floating-point classes to those names, and patterns compare them.
It reaches Apple's platforms (`host/`): a type of a framework is its path, each file imports the
frameworks it names, Foundation and `RydshiftApple`, and a framework the build's platform does
not have is an error where it is named; a call is Swift's own, each operand held in Rust's order
before it is converted, and each value crosses through `RydshiftApple`'s `Bridge`
(`host/conversion.rs`); a closure a binding hands the platform is a closure literal of the
platform's type over the runtime's `Callback`, each call entered through `Boundary`, one called
only during the call dropped once it ends (`host/callback.rs`). What Swift awaits is the
runtime's future of it, `RydshiftApple`'s `awaiting` over an async closure that awaits the call
and converts what it gives, and a Rust future a binding is handed, or a closure it is handed
gives, is the runtime's future of it, one of the crate's polled through its witness
(`host/future.rs`). A trait that stands for a protocol
of Swift's (`adapter = ..`) is a protocol of its generic parameters and witnessed supertraits,
beside what makes an adapter (`_adapt`), and each impl's witness names those members and has its
adapter, an `NSObject` subclass of the main actor's that holds the impl's value,
drops it in its `isolated deinit`, and has a method for each requirement the impl writes and
none other, each an entry through `Boundary` (`host/adapter.rs`, `host/requirement.rs`). A trait
that stands for a protocol a type conforms to itself (`protocol = ..`, SwiftUI's `View`) has no
protocol of its own: its impl is an extension of the type that conforms (`host/direct.rs`), and a
bound by it a Swift constraint, handed no witness. A specialization or a conformance under a
Rust-only bound uses a nominal conformer that holds the value and the impl's witnesses. The
driver creates that conversion only for binding receivers and arguments; a binding output is
converted from its declared Swift representation and cannot contain the operand-only conversion.
What
only the platform knows, a struct with
`opaque = ..`, is `some P`: a local of it is inferred. A flow expression that produces one is
lowered inside an inferred-result closure and bound where that closure is called, so no typed
storage has to name its hidden type. A
protocol with builders makes content of Rust's tuples and `()` where it crosses to the platform
(`host/builder.rs`: `TupleView`, `EmptyView`), as a builder's argument, a closure of what Rust
made, and as what a requirement gives. An impl of a type of the
platform's is a namespace of its own
(`impl<n>`), which nothing the framework declares can collide with. What runs on the main
actor is decided per item (`rydshift_ir`'s `host/swift/isolation/`, applied in
`items/isolated.rs`): an item is the main actor's where it takes or holds a value bound to the
main thread, calls a binding of the main actor's or one Swift awaits, names such an item or a
type whose glue runs there, or uses an isolated conformance, and a trait impl's witness
conforms on the main actor (`@MainActor P`) where a method or a default it takes does, or its
trait stands for a protocol of Swift's. Everything else runs on any thread, and a thread's
closure keeps the isolation of the code it is written in. Code of the main actor's makes what a call through a bound it is
handed gives through the runtime's `Fresh`, as Swift holds what a conformance that may be
isolated gives apart from the caller's values. A static made by code of the main actor's is a
main-actor static, including its lazy first read. A value bound to the main actor may implement
`Send` or `Sync`: Swift sends its handle while every operation remains actor-isolated. It
declares two decisions of the program's (`decisions.rs`): `platform`, `macos` (the default),
`ios` or `maccatalyst`; and
`deployment`,
the oldest version of the platform the program runs on, by default the runtime's baseline
(`ApplePlatform::baseline`, macOS 15 and iOS 18): a call newer than it runs inside `if
#available`, which its token proves, and a detection it covers is `Some` without asking
(`host/call.rs`). A binding the build's
platform never has is an error where it is called. How it reaches Apple's frameworks, and
how an app is tested on each platform, is `docs/apple.md`.
`conformance/` answers the conformance runner: it refuses a Swift older than 6.4, which
`.swift-version` pins for swiftly, builds the runtime with SwiftPM and finds it where SwiftPM
says, compiles a build's library and each dependency as a Swift module with `swiftc -O`, file by
file in batches on every core (a whole-module build runs the SIL optimizer on one thread, and
the suite's library outgrows the build's time that way), its entries into one program that
runs each by name and each binary into its own with `swiftc -O -wmo`, and fails on any warning but
`unreachable_code`, Swift's report of a branch of the Rust program that its constants make
dead. A build for iOS or Mac Catalyst is only checked (`conformance/platform.rs`): the
runtime's modules are built for the platform's target and the library type-checked against
them.
