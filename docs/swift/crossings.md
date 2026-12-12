# What crosses between forms

## Callables

The callee takes such a parameter, and one of its impl or trait bound by `Fn…`, with the locations a
call hands, so a value the caller holds without them, or as a Swift function, crosses the call: an
argument that holds one inside a tuple, an array, an option, a result, a reference or a struct of
the crate's without a destructor its type keeps is rebuilt around the callee's form of it, and what
the call gives back around the caller's (`generics/crossed/`), as are a `ControlFlow`, a `Poll`, a
`Bound` and a `MaybeUninit` of one; a struct or an enum of the crate's that keeps its destructor
keeps, made again, one that runs the original's over a view of itself that crosses each field back
as it is read and again as it is written (`crossed/adts.rs`), and a parameter the type's own
declaration takes as a function is held alike on both sides; a lazy cell not yet made is made by
forcing the original.

## Iterators

An iterator of the standard library's crosses as one of its class of the runtime's, its state kept:
an owning one's elements crossed, an adapter around a view of what it adapts whose items cross as
they are given, and its closures handed what they were written for crossed back, and one the runtime
holds as its `Iter` as such a view, an object of an iterator trait among them; one lent mutably is
such a crossing, whose state the original takes back as the call ends (`crossed/iterators.rs`,
`iter/Crossed*.swift`).

One handed for a type parameter that the function, its impl or its trait bounds as an iterator of
what it holds otherwise (`I: Iterator<Item = F>`) is instead the runtime's view of it, which steps
the caller's iterator itself, by value, in place or through a view of a place, and is given back as
the caller's iterator (`Iter.uncrossed`), wherever a value names the parameter: the call hands the
view's witness of each of its bounds, `Iterator`, `DoubleEndedIterator` and `ExactSizeIterator`
through the iterator it crosses, `Clone` and `Debug` by that iterator's own impls
(`iter/CrossedWitnesses.swift`), `Default` as the view of a new one the caller's impl makes,
`AsRef<[T]>` as the elements the caller's impl views, each crossed as the code handing the view
registered (a vector's `IntoIter` and `Drain` and a slice's `Iter` and `IterMut` view the elements
they have left, a `Drain` as the any iterator Swift holds it as, `iter/ElementsViewed.swift`),
`ToOwned` by the view's `Clone`, `Any` by the identity of the caller's type, and the conversions and
borrows of itself and `IntoIterator`, which every type or iterator has, as at any type
(`handed/iterated/standard.rs`); a marker has no witness, and no standard iterator meets another
trait.

## Traits of the crate's

A trait of the crate's is the module's forwarder of views, each requirement the caller's impl's,
handed of a view the view itself where that impl's witness is instantiated at it, the caller's
iterator where it holds that as the caller does, and that iterator crossed to it otherwise, a place
of one written back as the call ends, and a `Self` it gives viewed as the view it was handed, each
inside the types a program value's forwarder crosses its value inside, a function or a function
object called through one of the other side's, and an iterator object viewed
(`forwarder/nested.rs`); each type parameter and associated type of the trait is what the callee
holds what the bound hands it or fixes it at as, a type that names the view held as the view,
crossed each way through the caller's and the impl's form of it, and the witness of each bound the
trait declares on one the witness the call hands for that bound at the callee's types, the view's
where the bound is of the view, or, where the call hands none, the one written at the callee's form
from the proof at the caller's types the bound's proof carries of it (`Proof::members`, a function's
`Clone` or `Copy` as a call hands it, the view's witness of a bound of the view), a supertrait's
forwarder taking the forwarder's own witness of the same bound (`items/traits/forwarder/viewed.rs`,
`handed/iterated/forwarded.rs`, `handed/iterated/witnessed.rs`).

A trait object of the crate's a requirement takes or gives naming the view crosses as the module's
crossed conformer of its trait, made inside the forwarder of the original and of a closure crossing
each value its methods take or give as the forwarder crosses it; the methods vacant in the vtable of
the object at the caller's types pick the conformer, and the witness of each bound of their own of
the others, at the original's form toward either side, is a generic of the forwarder the code
handing the view writes from the proofs the proof of the bound carries of each object its trait's
methods name (`Proof::objects`), a forwarder handing the forwarder of each supertrait of the crate's
the generics that stand for that one's; where the impl holds the type such a bound bounds, its own
iterator, otherwise than the caller, its witness is written at the impl's form as at any iterator
for the iterator traits, `IntoIterator` and the conversions and borrows of itself, and is otherwise
the caller's reached through the crossing the code handing the view registered of the two forms, and
of the iterator's elements: the runtime's `Converted…` of `Clone`, `Debug`, `Default`, `ToOwned`,
`Any` and `AsRef<[T]>` (`iter/ConvertedWitnesses.swift`) and, of a trait of the crate's, the
module's converted forwarder, each requirement the caller's impl's, the form it takes and gives
crossed, a parameter of the trait the impl holds otherwise, what the iterator yields or a type
holding it, at its form and crossed as the form is, by what the code handing the view registers of
each type a bound of an object's method names so (`object_bound_members`), and each supertrait's
witness the one at the form.

The impl proving such a bound may hold the iterator, or a type the bound names, as a form of its
own, neither the caller's nor the giving impl's: an impl over every iterator holds it as its view,
of the item its bound names, and one over the standard library's iterator as that iterator; the code
handing the view then registers what crosses the caller's form to and from the proving impl's, for
each bound the proof of the object's methods carries and for the objects of each supertrait of the
crate's, whose impl's own type crosses to and from the caller's as the bound's impl's does
(`crossed/views/objects.rs`, `objects/conversions.rs`).

A forwarder, of views or converted, crosses a value between two forms on the callee's side through
what the caller holds it as, a generic of the forwarder (`Caller_<name>`,
`CrossedViews.converted(_:via:as:)`), so every registration is keyed by the caller's type and one
form, and two calls whose callers hold a value as different types, as a closure that owns nothing
and one that owns a value with glue, never share one, however their calls interleave. Each pair of
forms a converted forwarder crosses is proved as its witness is written to be one type, or two the
code handing the view registered the crossing of each way, and a witness written before the code
registers, as a trait object's impl's is, once it has; any other is a defect of the compiler
reported as one (`crossed/views/recorded.rs`).

Toward the impl, a bound of the view the call hands no witness of is written as any such bound is,
from what its proof carries of its members and objects, the view's forwarder crossing what the bound
names beside the view, and the glue of what a method's own bound gives of the view or of the impl's
own iterator is the glue of what that side holds the item as (`handed/iterated/objects/sides.rs`)
(`forwarder/converted.rs`, `handed/iterated/converted.rs`) (`forwarder/viewed/objects.rs`,
`handed/iterated/objects.rs`). What views a new iterator of the caller's, and crosses one to such an
impl, or a type the bound names otherwise, and back, the code handing the view registers by the two
types it crosses between (`crossed/views.rs`, `iter/CrossedViews.swift`), and its glue, an impl's
witness is instantiated at the view, and an inherent impl's function is named at its type as the
callee holds it (`handed/iterated.rs`, `crossed/stand_ins.rs`).

A parameter of generic code instantiated at a type whose impl of one of its bounds is instantiated
so is held as that impl holds its `Self`, handed the glue of that (`handed/selves.rs`), where a
projection that type names, of what one of the impl's bounds gives, is the type the impl the call
selects for that bound gives, and its glue the associated type's of the witness the impl's witness
is instantiated at for it, and an object made of such an impl holds its value crossed so too. A call
of such an impl's method crosses what its types name of an associated type of the crate's, as a
field of `Packed<I, C>` holds `C::Elem`, as the type the impl of the crate's the call's proof
selects gives (`selected_normalized`, `handed/selves.rs`).

## Objects, futures and channels

A box of a function, as a `dyn Fn` is held, crosses as the function; a lock's poison and a failed
send are made again around what they hold crossed; a join handle is a handle of the same thread
whose join crosses what the thread gives; and a channel's end is a view of the caller's, which
shares its counts and crosses each message back as it is sent and each it receives
(`crossed/standard.rs`, `sync/mpsc/ChannelEnd.swift`), as is a heap's guard, which reads the
caller's greatest crossed and writes it crossed back. A `dyn Future` crosses as a future that polls
the original and crosses what it gives (`future/FutureCrossed.swift`).

An object of a trait of the crate's crosses as the module's conformer of the trait's object protocol
(`_CrossedObject<index>`, `items/objects/declaration/crossed.rs`), generic at the types the object
fixes on the side it reaches and on the original's, which holds the original and a closure crossing
each value a requirement takes or gives that names one of them: each requirement, its supertraits'
of the crate's and `Iterator`'s too, calls the original's with what it takes crossed back and
crosses what it gives, a place handed `inout` crossed back as the call ends however it ends, and its
drop is the original's (`crossed/objects.rs`). The runtime's object of a supertrait of the standard
library's it gives, and such an object handed on its own, crosses as one of what reaches the value
crossed each way (`lang/DynCrossed.swift`).

A method with bounds of its own is handed their witnesses, and the glue of what they give, at the
side's types, which the original's takes at its own: the conformer is generic at those too, tied to
the original's members as the requirement ties its own to the side's (`crossed/bounded.rs`), and the
crossing site writes them from the proofs of the method's bounds at the object, which the driver
makes of each object a body's values hold (`Body::objects`), found by the object at the caller's
types with each part a standard iterator's type names again that has no glue left out, as the driver
names what an iterator owns only where it has glue (`objects/proved.rs`): toward the callee what a
call of the method there hands, toward the caller what a call of generic code hands for a bound of
the same type. Where both sides write each member of the object alike, the object crosses as itself
and its methods are handed the witnesses their callers hand. Where a bound is a `Clone` or a `Copy`
of a closure the caller holds as an `Owning`, which the body that made the object cannot prove, the
slot is the runtime's `OwningClone` or `OwningCopy` (`crossed/remade.rs`). Where a bound does not
hold at the object, the method's entry in the vtable is vacant and the conformer's requirement
unreachable, so the module declares a conformer per trait and set of vacant methods, and one per
trait whose methods adapt the witnesses their callers hand them instead, which a forwarding enum
crosses an object by, by Swift's cast or by recasters.

A trait whose own bound by a function trait erases a parameter takes it, in its protocol and its
objects' alike, as the `Owning` or function the bound spells out, whatever the object fixes it at,
and a call through such an object is a call of the object's witness, handed what a call through a
bound hands (`declaration/erased.rs`). Each conformer holds such a parameter as that form, as the
impl's bounds give it. A supertrait of the standard library's whose object names such a parameter is
viewed in two forms: at the types the object fixes, which an upcast, a call of the supertrait's
methods and generic code bound by it at those types take, and as the trait's protocol writes it
(`Erased<Bound>`), which the object's witness of the trait gives; a conformer gives both of the
value, and a crossed one gives the original's second form as itself (`ViewForm`,
`objects/viewed.rs`).

An object made of a value whose impl takes a parameter as a function is made at the impl's types,
each type it fixes what the impl declares or, of a supertrait, what the impl of the supertrait the
proof carries gives where its `Self` and arguments are the impl's, or what the trait's declaration
fixes where no proof carries that impl, as `trait Op: Fn(u8) -> u8` fixes `Output`
(`made/members.rs`), of the value crossed to the impl (a copy where it is lent shared, a view of its
place where the object owns it or lends it mutably), and crosses back to its maker's as an object
given back does (`crossed/made.rs`), an object of the standard library's as one generic code gives
back crosses. A method that takes the box is handed a box of what the view reads, which the call
consumes with the object.

## Associated types generic over parameters of their own

A projection is the associated type of the witness the caller hands, of the caller's types, so a
value of one is the same on both sides and crosses as itself. A value of an associated type generic
over parameters of its own, which no protocol declares, is `Any` where generic code holds it, in a
protocol's requirement and where a bound in scope proves its trait: the impl's witness gives its
glue and the witness of each of its bounds at the type's arguments, generic at them, their glue and
the witnesses of the bounds the type declares of them, which name the trait's parameters as each
side names them (the protocol its associated types, the impl what it gives the trait, an enum the
impl's witness's), and the kind of each layout the impl's proofs need of them, which the use hands
(`Required<index>`), and an enum beside the protocol forwards to it (`traits/erased_associated/`).

For a trait of the standard library's the enum is the runtime's erased witness of it
(`Erased<Trait>` of `<Trait>Witness`, `lang/erased/`), declaring each associated type of the
protocol as the bound fixes it and `Any` otherwise, and each supertrait's witness the runtime names
as the runtime's enum generic at it (`erasures.rs`); for one of the crate's it conforms to the
trait's protocol itself, each requirement opening the impl's witness and calling its own, values
read back part by part, a function through a closure, and each witness the protocol names, of a
supertrait or of a bound of an associated type, is an enum beside it, generic as it is, that opens
the impl's witness and reaches the one that names (`forwarded/`).

A requirement whose where-clause fixes what a witness it is handed gives by the protocol's
associated types hands the impl's an adapter of that witness beside the enum, generic at the witness
and at the opened witness's types: the runtime's erased witness of a trait of the standard
library's, whose `erased` is the witness handed, or an enum of the crate's trait's protocol that
forwards to it, and the runtime's `RecastGlue` of glue (`forwarded/adapters/`); glue of what an
adapted witness gives is handed as itself where the adapter gives what the witness does, and as
`RecastGlue` at what a clause fixes.

A struct or an enum of the crate's a requirement takes or gives is made again of each field recast,
of the variant it is, by a function of the type's declared beside the enum, generic at what each of
its parameters is on either side and handed what makes one of the other, and back where it holds one
that keeps its destructor, which calls itself where the type holds itself (`forwarded/adts/`),
generic at each projection it holds after its parameters and at nothing of a constant, a projection
of an associated type through the witness of its bound being the opened witness's on the impl's side
(`leaves.rs`); one that keeps its destructor keeps, made again, one that runs the original's over a
view of itself that makes each field back as it is read and again as it is written (`adts/kept.rs`),
and a trait object of the crate's crosses as the module's crossed conformer of its trait, each value
its methods take or give made the other side's as the enum makes any (`adts/objects.rs`); a method
of it with bounds of its own hands the original's an adapter of each witness its caller hands it, at
the original's members, which Swift casts each value of as an adapter of a requirement's witness
does (`forwarded/adapters/`), so the method is reachable wherever its caller proves its bounds, as
the vtable of the object at the types Rust runs it at has it.

Where Swift's cast makes no value of a member as one side holds it one of the other's, as a member
that holds the associated type inside a vector, an option, a box, an array, a result or a type of
the crate's, the conformer is generic at a recaster of each member too (`items/recasters.rs`,
`Recasters.swift`), which the crossing site writes of the two forms: the runtime's of each type that
holds a value, made around the recaster of what it holds, a cast where Swift's makes each the other,
and a recaster of a type of the crate's declared beside the enum, generic at the recaster of each of
its parameters, that calls the type's function each way (`adts/recasting.rs`). Each adapter then
reads every value through the recaster of what its clauses fix, the runtime's `Recasting<Trait>` of
a trait of the standard library's, that of `DoubleEndedIterator` or `ExactSizeIterator` generic at a
recaster of the items of its impl of `Iterator` too, which a clause fixes as `Bound0.Item`
(`Erasure::held`), an enum of a crate's trait's protocol generic at a recaster of each associated
type fixed, which makes the opened witness's its own, and `RecastGlueThrough` of glue; what a clause
fixes at a type of the crate's holding a member is made by that type's recaster, declared beside the
conformer with the type's function, and the adapters such an enum's own requirements hand read each
value through its recaster composed with the cast of the opened witness's (`ComposedRecaster`),
where Swift's cast does not make every fixed type the other side's. A type of the crate's that holds
such an object is made by a function handed, beside its closures, a recaster of each parameter,
which makes the parameter either way and gives the conformer of the object its members' recasters,
and its callers hand it the recaster of what each parameter is on either side.

A `&mut` such a conformer or a forwarding enum's requirement is handed at a type no cast makes the
other side's, whose borrow ends with the call, is read out made the other side's and written back as
the call ends, however it ends, so what the callee changes in place, as a vector it pushes to, which
the recast makes a new value of, is the caller's as Rust leaves the place, a panic's unwinding
included (`crossed/method.rs`, `forwarded/functions.rs`, the runtime's `MutRef.lent`). One whose
borrow outlives the call is a view of the place, and a value in a place, which a `&mut` a
requirement or a crossed conformer's method takes or gives refers to, as vectors nested in a vector,
is made with each vector, deque or box it holds a view of the other side's, each of whose changes is
made that one's too, in place, and which crosses back as that one (`Crossing::Placed` in
`items/recast/`, `adts/objects.rs`, the runtime's `Placing.swift`): a vector the caller pushes to
through a `&mut` the impl gives back, of what it was handed or of its own, is the one both hold, as
Rust's `&mut` is one place. A `&mut` of a vector, a deque, a box or a slice that generic code keeps,
as what it gives back holds it, crosses the same way, a view of the place rather than a copy taken
back as the call ends (`generics/handed.rs`, `crossed/placed.rs`).

Generic code holds a `&mut` of a type parameter or a projection as a `MutRef` whatever it stands for,
and code that names the type holds one of a runtime object as the object, and one of a slice as a
`MutSlice` (`crossed/lent_places.rs`). Wherever such a borrow passes between them it is made the
other's: an argument becomes a `MutRef` of the object, and a result reads the object out of it, inside
an option, a tuple, a collection, an iterator's item, a future or a function's signature too. A field
declared as one is converted as it is read, matched or built, and a write to the field goes through a
place that converts what is written (`body/adts/fields.rs`). A call through a trait object converts
by the object's type arguments and the associated types it binds (`handed/objects.rs`). A projection
only the caller knows, by an equality of its own bounds, is the type its call names there
(`Instantiation::know_types`).

A bound by an iterator trait, `Extend`, `FromIterator`, `Sum` or `Product` is the runtime's erased
witness, which forwards to the impl's where the bound fixes the items, as the impl's are then the
same type, and, where it leaves them open, to the impl's read at the `Any` that holds them
(`RecastItems`, `docs/swift-runtime.md`); every bound of one type by an iterator trait whose witness
names its impl of `Iterator` names one erased iterator, the enum of its bound by `Iterator` or one
beside the protocol that reaches the impl's through the first such bound's witness, as generic code
bound by two of them asks that they agree. An associated type of such a bound the bound leaves open,
`<C::Span<V> as Described>::Part`, is `Any` too, and its glue and witnesses are read through the
enum the body's proof of the bound gives (`Body::erased`, `witnesses/associated/projections.rs`).

Where `Extend`, `FromIterator`, `Sum` or `Product` names its item by a type parameter the code's
bounds pin to the item of what it is handed, as `FromA: Extend<A>` handed an iterable of `u8` in an
`unzip` whose `Self: Iterator<Item = (A, B)>` gives `(u8, u8)`, the iterable's witness is handed
with its items read as the parameter (`RecastIntoIteratorItems`, `witnesses/calls/iterated.rs`):
Swift's generics cannot state that a parameter is one type.

An impl's member that meets a requirement reads such a value back as the impl's type, inside an
option, an array, a tuple, a vector, a deque, a box, a result or a `&mut` too, and a place the
requirement takes `inout` as a variable of the impl's type written back however the call ends
(`items/recast/`); a place an impl's method takes is its requirement's at the impl's types
(`adapted/mod.rs`'s `place_at_impl`). A call that knows the impl, by the proof of the callee's
bound, hands such a value as itself and reads back what the callee gives (`crossed/erased.rs`), and
generic code whose type parameter is held as an impl's `Self` holds a projection of one as `Any`,
dropped by the enum's glue (`handed/selves.rs`). A constant of such a type's own is a placeholder
kind its requirements and enums are generic at after the glue of its type parameters (`ConstValue`,
handed as a metatype), which a projection gives as the kind of the constant it names and the impl's
member reads its own constant from.

## Places and collections

A place the callee takes `inout` is handed a temporary of its form, crossed back to the place on
every exit from the call (`crossed/inout.rs`); a box of a function is the box, which takes in place
what the callee wrote (`Owning.assign`). A struct or an enum of the crate's met again inside itself
crosses through a local function of its own that calls itself where it recurs (`crossed/adts.rs`).

A range of values, a cursor, a `Take`, a `Chain`, a `BufReader`, a writer, `Read`'s iterators, a
cell's or a lock's guard, a set of either kind and a heap are made again around what they hold
crossed, and one that reaches what it holds through closures reaches it through the crossing each
way (`crossed/adapters.rs`, `io/IoCrossed.swift`); a writer lent mutably is a view of the caller's
that shares its buffer, a mutable slice handed `inout` a view of the caller's elements, and a `&mut`
of a vector, a deque or a box of anything but a callable, which is the object, a view of the other
side's whose every change is made that one's too (`crossed/placed.rs`, the runtime's
`Placing.swift`). Each object of the runtime's an element holds is a view of its own: a vector, a
deque or a box, a map or a set (`HashMapPlaced.swift`, `BTreeMapPlaced.swift`), whose keys, which
nothing changes in place, are made each way, a box of an object of a trait of the crate's, which
holds the crossed conformer of it, and each such object in a struct or an enum of the crate's, a
tuple, an array, an option or a result, made again around them (`Crossing::Placed` in
`crossed/adts.rs`); a place of a `&mut` crossed as a `MutRef` reads its value so. An object of the
runtime's in a standard type made again around what it holds, a list or a heap, crosses in no shape
written yet. A crossed conformer crossed back to its original's side is the object it holds (the
runtime's `CrossedObject.made`), so an object a view holds is the one it was however often its
changes are made its source's.

A collection lent mutably, or a map's or a tree's entry handed, is a copy the original takes back as
the call ends (a tree's entry at the same pair or edge of its copy), and an entry or a heap's guard
given back of a copy is the entry of the same bucket, pair or edge, or the guard, of the caller's
(`crossed/lent.rs`, `HashMapLent.swift`, `BTreeEntryLent.swift`, `MapsLent.swift`). A map whose keys
hold such a closure, through a type of the crate's with its own `Hash`, `Eq` or `Ord`, crosses its
keys with its values, lent, handed or given back: the copy hashes and compares each key crossed
back, so the keys' impls run as often and in the order the original's would, and the original takes
back keys and values in the layout the code left them (`KeyedLent.swift`).

## Values of the program's types

A value of a type of the program's that implements the function trait a parameter is erased by
crosses as the `Owning` that calls the impl's `call`, `call_mut` or `call_once` on the place that
holds the value, by the proofs the call hands, or a construction of a type that declares the bound,
which carries the proofs of its type's bounds (`generics/programs.rs`, `lang/OwningProgram.swift`);
a read of its field gives back the value, and a write of a part of it writes the value's place.
Moved in, it owns and drops the value unless a call by `FnOnce` took it; lent, it calls through the
caller's place; given back, it is the value again.

Each other bound of the parameter is the value's own impl read through what holds it, the `Owning`,
which conforms to the runtime's `ProgramHolder` (`generics/program_witnesses.rs`,
`lang/OwningProgram*.swift`): a value of `Self` is read as the value, a `&mut` of one is the place
the holder holds it in, and a `Self` given back is the function made of it as the holder was. The
runtime has such a witness of each trait of the standard library's a bound names beside a function
trait: the formatting traits, the comparisons, `Ord` as its impl writes `max`, `min` and `clamp` or
not, `Hash` and `Hasher`, the io traits, the iterator traits, the conversions, the views, the
operators, `Future`, `ToOwned`, the `?` traits, `Error`, `ToString`, `Any` and the rest
(`ProgramName`). A trait that takes or gives the value's own type reads it through what holds it
too: an operator's right-hand side and output by a side (`ProgramSide`), an owned form, a view, a
deref or an index of itself, an index by it, an iterator of values of its type, a sum, a product, a
gathering or an extend by them, and the standard library's `Borrow`, `BorrowMut`, `From` and `Into`
of every type at itself, which give what holds it; a requirement of a trait of the crate's takes and
gives it as itself or in an `Option`.

A trait that makes a new value, `Default`, `From`, `TryFrom`, `FromStr`, `FromIterator`, `Sum`,
`Product` and the `?` traits, makes the function of it by a maker: one the module declares for the
type (`ProgramMade…`), or, where the type names a parameter of the code that hands it, which no
declaration of the module can name, one that code registers as it hands it (`ProgramMakers`,
`ProgramRegistered`). A trait of the crate's is read by a forwarder the module declares the first
time it needs one for the members of its protocol that are the value's type, generic at the impl's
witness, the holder and a maker where it makes values (`items/traits/forwarder.rs`), and a clone is
the function of a clone of the value, cloned at the location generic code clones at. Refused are a
trait that names the value's type inside another type than an `Option`, as `Vec<Self>`, an
`IntoIterator` of values of its own type, and an iterator of values of its own type whose impl
writes a member of `Iterator` beside `next` and `size_hint`.

Where both are `Owning`, the new one is the old one's `adapted`, which drops it and whose clone or
copy is made of the old one's. A value that takes the locations a call hands, handed to the standard
library, is handed the line of the method of the function trait the library calls it through, which
a function reads. Iterator `map` also hands a tracked closure the exact call line inside core
recorded by the location oracle. Other unmodeled library calls use `Location.libraryCall`. Every
callable type parameter is therefore erased before its body is lowered; a call of an unerased type
parameter is an internal diagnostic.
