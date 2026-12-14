# Trait objects

## Objects of the crate's traits

A `dyn Trait` of the crate's is an existential of the `Object_<Trait>` protocol beside its witness
protocol (`items/objects/`). `Dyn_<Trait>` contains witness-generic `Boxed`, `Placed` and `Lent`
conformers, which hold the value and its drop glue and call the impl witness directly, without a
closure per method; a boxed function pointer uses the same conformer. The object protocol refines
each crate supertrait's object protocol, so Swift performs an upcast itself; its requirements
include formatting and `Any` where those are direct or transitive supertraits. `Dyn_<Trait>` also
declares a `Witness_<path>` of each crate supertrait, direct or transitive. Each conforms to the
supertrait's protocol with the object as its `Value`, and calls the supertrait's methods on the
object as the object protocol inherits them. Generic code bound by a supertrait is handed that
witness (`items/objects/declaration/supertraits.rs`).

Each requirement of an object protocol is named for its trait's path from the Swift module of the
crate that declares it (`made_shapes_Conv_shared`), so an object whose trait has two supertraits of
one name has the methods of both (`object_trait_name`). `<Trait>` below is that path where it
begins a requirement.

Swift refines a protocol once, so a supertrait whose protocol, or one it refines, the object's
protocol already refines at other arguments (`Conv<String>` beside `Conv<u8>`, through `Right`
beside `Left`) is viewed instead (`Inherited::Viewed`): the object protocol requires
`<Trait>_viewed<Bound>`, which each conformer meets with the supertrait's `Placed` or `Lent`
conformer over the same value, at the impl of the supertrait the value's impl names, with the
conformer's layout and glue (`declaration/viewed_user.rs`). A call, an upcast and a borrow through
such a supertrait go through the view, which drops the value where an owning object is upcast.
`Dyn_<Trait>` declares a witness of each supertrait at each object it is reached at, the second and
later of one trait suffixed by their count; one reached through a view calls the supertrait's
methods on the view (`shape/parameter_bounds.rs`).

A bound a trait or one of those supertraits declares on other than `Self`, as `Made: Debug` of
`trait Conv<Made: Debug>`, is named by the impl's witness, so the object's witnesses are generic at
the impl of each (`ObjectParameterBound<index>`). The vtable proof carries those impls at the
object's types, after its other proofs (`ProofSource::Vtable::reached`), and whoever names a
witness finds each by the bound at the object's types.

## Objects of the standard library's traits

An object of one of the standard library's traits is the runtime's (`DynDebug`, `DynDisplay`, the
other six formatting objects, `DynError`, `DynHasher`, `DynAuto`, `items/objects/standard.rs`, a
`dyn Any` the runtime's `DynAny`, which an `Any` supertrait is held as and downcasts by the identity
of its type (rustc's `TypeId` hash, a caseless enum of the module per type, `witnesses/names.rs`;
`&'static str`'s and `String`'s, the payloads the runtime makes, are handed the runtime in the
program's standard-library table), `items/objects/any.rs`, each with the drop glue of a value it
owns, and a `dyn Iterator` the runtime's `Iter` of its items, whether boxed, borrowed mutably or
shared, or held by an `Rc` alone or in a `RefCell`, whose allocation and borrow flag remain shared).
Calling `Any::type_id` on another standard trait object dispatches statically and identifies that
object type rather than its concrete value. One held in the last field of a struct of the crate's,
or a struct nested there, makes the struct again around it (`items/objects/within/structs.rs`);
behind a `&mut`, in a cell or a lock and through a raw pointer the struct is a `MutRef` that makes
it again each time it is read and writes its other fields back to the value it was made of. A struct
made so that keeps a destructor keeps that of the struct it was made of, run on that struct. An operator's object (`dyn Neg<Output = i32>`) is a `DynAuto`, whose
impl of its operator generic code is handed is the runtime's `HoldingObject` one at `DynAuto`, never
called, as Rust applies no operator to an unsized value (`ops/HoldingOperators.swift`). `Any` of a
`dyn Any` is the runtime's `DynAny.Vtable`, and of an object whose trait has `Any` as a supertrait
its namespace's `AnyVtable`, each generic at the identity of the object's type, which the vtable
proof carries last: `TypeId::of` of it gives that, and `type_id` of a value, which generic code asks
of the witness (`AnyWitness.typeId(of:)`), the identity of the value the object was made of.

## Receivers and associated types

A `self: Box<Self>` method is handed the box it was made of. A pin is what it pins, so a method
taking `Pin<&mut Self>`, `Pin<&Self>` or `Pin<Box<Self>>` is held as one taking the pointer it pins.
A mutable projection of a `Pin<Box<T>>` is a `MutRef` over the box's value, so writes keep the box
as their place.

An object of a trait with associated types names each by the name the trait's protocol gives it,
which the object's own witness declares; a type parameter of the trait is a primary associated type
of the object protocol too, before them, so `dyn Convert<u64>` is `any
Object_Convert<Swift.UInt64>`. What a method of the vtable names of a bound is an associated type as
well: what a bound of an associated type gives, and what one of the trait's own parameters does, as
`I::Item` in an object of `trait Feed<I: Iterator>`. Each conformer takes it from the witness of the
bound the impl's witness holds, and an object of a trait that extends this one from the supertrait's
(`items/objects/shape/bound_items.rs`). An object that names what a parameter's bound gives is
refused where generic code holds it in another form than its caller.

A `self: Rc<Self>` or `self: Arc<Self>` method is a requirement generic at the object's `Rc`, which
the call hands first and consumes, and of which the conformer hands the impl an `Rc` of the value
sharing its counts (`Rc.handedOn`, `lang/Unsized.swift`).

## Supertraits

A concrete value converted to `Box<dyn Error>` carries the `Error` proof the standard conversion
requires; text takes the standard library's dedicated error path. Calls of `Error::source` through
`Box` and `Arc` use the held error's witness, including when a box holds a concrete error or an
`Arc` holds an erased one.

Upcasting a user trait object to its `Debug` or `Display` supertrait makes the corresponding runtime
object from the vtable's formatting entry and retains the owned object's drop entry.

An `Error` supertrait makes `Display` and `Debug` the object's own formatting, reached through the
impl's `Error` witness, and adds `Error_source` to the object protocol; the object's namespace
declares its `Error` witness, which generic code bound by `Error` and the object's own witness are
handed, and an upcast to `dyn Error` makes the runtime's `DynError` of the object, which downcasts
by the identity of the value's type that only such an object keeps, as only its making site is
handed it. Upcasting a `dyn
Error` to either formatting supertrait does the same from the runtime error object's `Debug` or
`Display` witness. An upcast held by an `Rc` makes the supertrait object through the same allocation
and counts, retaining the source object's drop entry where the supertrait is a formatting object.

An `Iterator` supertrait adds its fixed `Item` and borrowed and owning iterator views to the object
protocol. Direct iterator calls and upcasts use those views and the impl's inherited iterator
witness. The namespace of an object whose trait has `Iterator` as a supertrait, directly or through
supertraits of the crate's, declares an `IteratorView` of it, and the runtime's `IteratingObject` of
that view is the object's `Iterator`: generic code bound by `Iterator`, or by the trait, steps the
value the object was made of in place through the view's held iterator, and takes it by value
through the owning one (`declaration/iterator.rs`, `iter/IteratingObject.swift`). An `Item` the
trait itself binds (`trait Stream: Iterator<Item = u32>`) is no generic of the object's witness,
which names the bound type in its place.

A supertrait of the standard library's the runtime has an object of (the formatting traits but
`Display` and `Debug`, `PartialEq`, the views, `Deref`, `DerefMut`, `ToString`, `fmt::Write`,
`io::Write`, `io::Read`, `io::BufRead`, `io::Seek` and `Hasher`) is a requirement of the object
protocol that gives that runtime object of the value, made by the impl of the supertrait the value's
impl stands on, and the namespace declares a `View_<Trait>_<Bound>` of it. The runtime's `Viewed…`
witness of a view hands every call to the runtime object's impl, so a call through the object,
formatting by the supertrait and generic code bound by it reach the value's own impl, and an upcast
to the supertrait's object is that object (`items/objects/viewed.rs`, `lang/ObjectViews.swift`,
`io/ObjectViewedWriters.swift`). A dereference's object names its `Target` as an `Iterator`'s names
its `Item`. An object of `Termination` handed to generic code takes the runtime's never-called impl
(`process/HoldingTermination.swift`), as Rust never reports an unsized value, and so does one of
`IntoIterator` (`iter/HoldingIntoIterator.swift`), and one of `SliceIndex`, generic at what it
indexes and reaches, each borrowed and lent, as generic code bound by it names them, as Rust indexes
by no unsized index (`slice/HoldingSliceIndex.swift`).

Each `HoldingObject` impl is generic at the object it is of (`lang/HoldingObject.swift`). A
supertrait of those traits, or of the operators, is held (`Inherited::Held`,
`items/objects/holding.rs`): the object's witness names that `HoldingObject` impl at the object as
the supertrait's bound, generic code bound by the supertrait is handed it, each type the trait
leaves open is the object's, and an upcast to the supertrait's object is a `DynAuto` that drops the
value as the source object does. The witness of an object with an `IntoIterator` or a `BuildHasher`
supertrait is generic at the impl of `Iterator` or `Hasher` of what that makes
(`ObjectMade_<Trait>_<Bound>`), which the vtable proof carries after those of its own trait's
associated types.

A `PartialOrd` supertrait's object compares for equality by the value's impl of the `PartialEq` it
stands on, which no impl of the trait names: each conformer is generic at it (`ObjectImpliedEq_…`),
and the object is made with the impl the object's proof carries. A `DoubleEndedIterator` or
`ExactSizeIterator` supertrait is an iterator supertrait whose item its `Iterator` names: the
conformer's iterator steps the value from the back, or asks its length, by those impls
(`BorrowedBack`, `BorrowedExact`, `BorrowedBackExact`, which needs the conformer to say both stand
on one `Iterator`), of the first trait with iterator supertraits the object's trait reaches
(`iterator_source`, which both the conformer's iterator and that requirement follow), and generic
code bound by them takes the runtime's `BackIteratingObject` and `ExactIteratingObject` of the
iterator view. An object of the standard library's, or one a trait of the crate's views the value
as, is the object of a supertrait of its trait by its runtime type's own upcast (`upcastRead`,
`upcastDeref`, `upcastBorrow`, `upcastPartialEq`, `upcastIndex`, `lang/StandardUpcasts.swift`). A
`dyn BuildHasher` is the runtime's `DynBuildHasher` of the hasher it makes, whose impl is generic at
that hasher's impl, which the vtable proof carries.

A supertrait of the function traits is the function the value is, the `Owning` a `dyn Fn…` is, which
each conformer keeps from where the object is made (handed the vtable shim's locations where it
tracks its caller) and the object protocol gives (`items/objects/callables.rs`): a call of the
object, its upcast to the function's object, which the driver makes a `TraitObjectUpcast`, and a
borrow of it handed where generic code takes a function are that `Owning`.

## The object's witness

The object's witness is generic at the impl of each bound its trait declares on an associated type
(`ObjectAssociatedBound<index>_<position>`, `shape/bounds.rs`), which the vtable proof carries in
the order the trait declares them, at the types the object fixes; the witness of a supertrait whose
associated types are bound is not declared, as only an object of that trait is handed what it is
generic at. Associated types fixed by the object are primary associated types of its protocol,
including the fixed type parameters and associated types of a user supertrait, which the protocol
declares again. One the trait binds, as `trait Pinned: Source<Item = u8>` does, is left open in the
protocol and fixed by the object alone, since Swift's runtime misreads an existential that fixes a
primary associated type its protocol pins (`shape/supertraits.rs`). One declared with
`where Self: Sized` is absent from the object as Rust requires, and its `Witness` is the impl
generic code is handed. A method requiring `Self: Sized` is absent from the object's vtable, while
its full trait witness supplies an unreachable implementation so generic code using the object-safe
part of the bound can still accept the object.

What holds a value is unsized with it by one walk of the two types, whatever stands between the
pointer and the value (`items/objects/within/`): what is made of the value itself is an object, an
iterator, a future, a function, the object of a supertrait or a slice (`leaves.rs`). An `Rc`, a
`Weak`, a `Ref`, a `RefMut`, a `Cell`, a `RefCell`, a `Mutex` or an `RwLock` on the way is the
runtime's `unsized`, which shares the counts of the allocation it was made of, the borrows of its
cell or the state and poison flag of its lock, or `viewed`, where what it holds is a struct or a
slice, which keeps a copy and is read and written through its place (`lang/Unsized.swift`). A
`BufReader`, a `BufWriter` and a `LineWriter` share their buffer with the one made `around` the
object. A `ManuallyDrop` is the value it holds, made an object that drops nothing. A handed `PartialEq` witness also says whether `Eq`
holds, preserving `Rc`'s identity specialization. A `Debug` witness similarly preserves a generic
iterator's trusted random-access specialization. A borrowed callable keeps its pointee's callable
signature when adapted for a library call. A callable represented by the runtime's owning object
supplies its drop glue when a generic value holds it.
