# Generic island functions the program calls

A generic function that needs an island is reached through an export where every caller is
Rust: a caller set aside with it, or a crate that links it and instantiates it in its own island
(`select/promote.rs`). A public generic function of the package is called by the program itself,
which is not Rust and instantiates nothing in the island. This is the design that makes it an
island function, and what of it is built.

## One instance at a proxy

Rust instantiates a generic function at each type its callers name. The program may name any
type, the crate's or one of its own making, so no set of instances compiled before the program
exists covers it. The island instead compiles each such function once, with every type parameter
instantiated at a **host proxy**: a type the shim writes into the island that holds a handle to a
value of the program's and the record its traits are called through. For each trait a bound of
the parameter requires, and each supertrait, the shim writes an impl for the proxy whose every
method calls the program's implementation through one import, so the function runs the program's
code wherever Rust would. A method's arguments and answer cross as any island function's do, an
argument as what an island function gives back, since the island writes it for the program to
read: one that borrows, as serde's `Unexpected` does, is written field by field, and a value the
island keeps, or a reference to one, as clap's `ErrorFormatter::format_error` takes, by its handle,
given up where it is moved and shown for the call where it is borrowed (`Handed::Kept`). One that is
`Self` is a new proxy over the value the program's method gave.

Where the program can call the function at no type the crate's own code does not, as a private
function only the crate's functions call, the island compiles it at each instance those make
instead (`select/choose.rs`): a value of a generic type made there is then the type every other
function of the crate takes, as `Slot<i64>` is, which one made through a proxy, `Slot<P>`, is not.
This is the package's own crate's choice. A dependency's functions are instantiated by the crates
that link it, at types it does not see, so its exports stay at proxies, and so do the island
functions the driver writes for island values and adapters, which its code calls through them.

The program calls the export with the value and its record, as it calls any generic function
(the whitepaper's §5: a call on a type parameter goes through a dictionary). It registers the pair
in a table of the instance, hands the island the handle, and the import looks the pair up and
calls the record's method. The proxy's `Drop` lets the program drop the value where Rust drops
it, through a second import.

### The protocol

The export reads first one entry per slot (below), the entry of its implementations, which a
method with no receiver (`T::default()`) is called by; it is kept in a thread-local for the call
and restored as the call ends, so a nested call has its own. Each value of the program's is then
an entry: one the island owns (`T`), or one it borrows for the call (`&T`, `&mut T`), which it
never lets go of. One inside another value the export takes or gives (`Option<T>`, a record of the
crate's generic over it) crosses as its entry inside that value's bytes: moved in, the island owns
it; inside what is lent, the island's copy holds it lent and hands it back with the copy
(`Forget`); given back, the program takes it again. The slot codecs of the program's holder say
which (`moving`, `reading`). Every method of every slot's traits has an ordinal: each slot in order, each
trait its bounds require and their supertraits once, each method in the order its trait declares
it. The classification and the resolver find the slots and their methods through one function
(`proxies/slots/`). The classification decides which methods a proxy forwards and records their
ordinals in the export; the resolver resolves exactly those, in that order, so the island's
numbering and the program's list agree.

`proxy_call(entry, method, input, length, panicked)` calls the method and gives the length of its
answer, which `proxy_answer(into)` writes where the island made room. `proxy_release(entry,
panicked)` drops a value the island owned. A value the island gives back is its entry, and the
proxy no longer owns it. Where the program's method or drop throws, the host keeps what it threw
by a number written at `panicked`, and answers with its message: the island resumes unwinding as
that panic, its outcome says the program panicked, and the host throws what it kept once the
export returns, so the program's panic is the panic the program's caller sees, after the island
has dropped what it held.

## Associated types

An associated type of a bound is fixed or free. A fixed one, `IntoIterator<Item = &'a Field>`,
is the type the bound names, which crosses as any value does. A free one, `IntoIter`, is a proxy
of its own, bounded by what the trait declares of it (`IntoIter: Iterator<Item = Self::Item>`),
and the program's record of the outer trait carries the record of the inner one.

The proxies are therefore **slots**, not parameters: a slot is a type parameter of the function,
or a free associated type of another slot's trait, in the order the slots are found, each
parameter's own slots after it. Each slot has a proxy, a holder in the program whose type is the
parameter or the projection (`<T as IntoIterator>::IntoIter`), an entry of its implementations in
the export's thread-local, and impls for what its bounds require; the impl of the outer trait names
it (`type IntoIter = __RydshiftProxy1;`). Every proxy is generic over the function's lifetimes,
which a fixed type may name (`IntoIterator<Item = &'a Field>`), and the export names the function's
proxies with those lifetimes elided, so rustc infers them at the call. Where no argument names a
parameter and another is an `impl Trait`, which forbids naming any, the export can neither name
nor infer it, and the function is refused. An associated type whose bounds ask for itself again is
refused too, as no finite set of proxies stands for it.

A type parameter that a bound of a type of no slot fixes is no slot either. `unzip` of an island
value whose `Item` is `(u8, u8)` declares `A` and `B` under `Self: Iterator<Item = (A, B)>`, which
makes each a `u8`: the island writes each as `u8`, a value of it crosses as one, and the records
its proxies' forwarding is handed are `u8`'s (`proxies/slots/fixed.rs`). The program calls the
function at the parameters it declares, which rustc cannot equate with the type inside the impl
that calls it, so the program keeps them; TypeScript writes the function at the fixed types under
an overload of its own generics.

A bound may ask a trait of a type that is no slot at arguments that name one, as `Iterator::eq`'s
`Self::Item: PartialEq<I::Item>` does where the item is `u32`. The island implements that trait for
that type (`impl PartialEq<__RydshiftProxy1> for u32`), which the orphan rule allows where a proxy,
or a reference, `Box` or `Pin` of one, is the first local type among the trait's arguments, or
where the trait is the island's own. The impl is the slot's, its methods called by the slot's
implementations with the receiver crossing as any value of its type does, and each associated type
must be one the bounds fix: a free one would be a slot of a type that is no parameter, and the
function is refused (`proxies/slots/others.rs`).

## Generic methods

A trait's generic method is called with a type of the caller's. Where the island calls one of a
proxy (`serialize_field::<V>`, `fold::<B, F>`), its own type parameters are the island's types, which
the program has to hold and call; where the program calls one of a value of the island's
(`Serialize::serialize::<S>`), they are the program's, which the island holds through host proxies
as it holds a slot. Each side therefore holds the other's values, and the calls nest as deeply as
the code does.

**Island values.** The program holds a value of the island's as an **island value**: a type the
driver writes into the crate, which holds the value's entry in the island and implements each
trait its bounds require by calling the island. There is one such type for each own type parameter
of each method a proxy forwards (`__RydshiftIslandValue<n>`), and one for each associated type of
its traits that the bounds leave free, which its impls name, so two parameters of one call never
share a type. A method's own type parameters are numbered apart from the function's slots and
from an island value's family, so one is never taken for the other where both are named alike. Each method of each impl calls an island function the driver writes beside it, which
takes the entry as a `u64` and the method's arguments: a generic method's own type parameters are
then the program's, and that island function is a generic island function with slots of its own,
proxied as any. A receiver that owns the value through a pointer crosses as that pointer: a
`Box<Self>` is the program's box of the entry, which the island takes the value out of into a box
of its own, and an `Rc<Self>` or an `Arc<Self>` is the allocation the program shares, whose
island's copy the island function takes as one of `dyn Valued`: reading it moves the value out of
the table into the allocation, which the method then takes as one of the island's type, its counts
the allocation's, and the program's entry names the value there until the program lets go of its
last strong reference, which moves the value back (`wire/island_values/housed.rs`). The island
value's `Drop` calls one more, which drops what the island holds. The
code is ordinary Rust, so rustc resolves and checks it, and each back end generates it as it
generates any.

The driver writes it once the crate is analysed, since only the classification finds which methods
are forwarded, and only selection which generic functions are exports of the island: the module
holds the families of those exports' proxies alone, as no other function hands the program an
island value. The analysis is run again with the module appended to the crate's root, which can
find more, until it finds none it has not written. Each forwarding is then a call of the program's
method at the island values, which the resolver resolves as it resolves any, so the program's
method gets the records of those types. The same code is written into the island's copy of the
crate, where each island function's body calls the island's half.

A family whose traits, what they are at, or their methods' signatures name what is private to a
module is written into a module of island values at the end of that module instead: rustc refuses
any item outside it whose header or bounds name what is private there, however it is reached. Of
several such modules, each is around the generic function the family is of, so the deepest sees
all of them; that module's code names what is in the root's module of island values, and what its
siblings' modules hold, by their paths. Its island functions are exported from the end of the
module around it, beside that module's own exports. What the program's analysis writes there is
one line, so no line of the file moves; a module whose end is in no source of its own, as one a
macro writes, refuses the method.

**The registry.** The island keeps each value it hands the program as an island value in a table
of the thread, by entry: a pointer to the value and the table of functions of its type, one per
method of the island value's impls, each instantiated at the island's type and, for a method
generic over the program's types, at the host proxies of the island function that calls it, which
the shim names. A value lent (`&V`, `&mut V`) is kept for the forwarded call and taken out as it
returns; a value moved (`V`) is kept until the program drops it, or hands it back in an answer, as
`fold` answers the `B` it was handed, where the island takes it out again as its own type.

**Methods of no value.** A method without a receiver (`B::default()`, `FromIterator::from_iter`,
`Error::custom`) has no entry. The island keeps a stack of types per thread instead: as a proxy
hands the program an island value, it binds the entry of the island's type of each island value of
that family, by the island value's name, for the forwarded call; the island function of such a
method reads the innermost entry bound to its island value, whose table it calls. The program's
code runs inside the forwarded call, on the island's thread, so the method is called for the type
the island value stands for there, and nothing of it crosses. A type's entry is interned by its
table, and kept for the run.

**Constants.** A method's own const parameter (`next_chunk::<N>`) crosses as its value, which the
program's method is called at.

**Trait objects.** A method that takes a reference to a trait object (`invalid_type` takes a
`&dyn Expected`) is handed one of the other side's values. The island hands the program its object
as an island value whose family stands for a type parameter bounded by the object's traits; the
program's forwarding takes a reference to that type and coerces it to the object, so the program's
method gets an object whose vtable is the island value's. The program hands the island its object
through the island function of an island value's method, which the driver writes generic over an
unsized type parameter in the object's place: the program calls it at the object's type, and the
island at the host proxy of that slot, which coerces to the object in the island.

**Places.** The island may put another value where the program lent it one to change: an
assignment through a `&mut T`, a `mem::swap`, a `mem::replace`. The proxy lent there is in a
`wire::places::Place`, which holds the entry the program lent the place by. As the loan ends, and
before any call of the program's code where the place was an answer kept for the call, the island
tells the host which entry is there now (`proxy_put`). The host moves that value into the
program's place, and what was there is held by its own entry from then on, which the island
drops, gives back or puts elsewhere as it does any value it owns. A value the island's code drops
or moves out of a place leaves it empty until another is put there, as in Rust.

**`Copy`.** A slot bounded by `Copy` has a proxy that is `Copy` and has no destructor
(`wire::proxy::Shown`). Its copies are of one entry, whose value the host copies each time it is
given back (`Proxied::copies`), until one is lent to change: that one takes an entry of its own
first (`proxy_copy`). The host lets go of the entries as the call ends. Where a bound has the type
outlive something, or the function's signature holds the type inside another, the island may keep
a copy past the call, so the host keeps them for the rest of the run.

An island value whose family is bounded by `Copy` is a program type that is `Copy` too. Its copies
are of one entry, which the island reads the value out of each time the program hands one back or
calls a method that takes it. Before the program changes a copy through a `&mut` method or lends
one to change, that copy takes an entry of its own (`island_values::renew`). The island drops the
entries as the call that handed them out ends, or never, where a bound has the parameter outlive
something (`Table::COPIES`).

**What a method is lent to change.** A method of the program's may put another value where the
island lends it one to change, so for the call the value is the program's: the island moves it out
of its place and hands it over as it hands any value, an island value by its entry, a value the
island keeps by its handle, and anything else as its bytes, the elements of a slice and the text of
a `str` among them (`wire/lent_out.rs`). As the method returns or panics, the host writes what it
left of each (`proxy_left`), and the island puts those values back in the places before it reads the
answer or unwinds. A place nothing is put back into would be read after its value moved away, so
the process ends there, as it does where the host breaks in any other way.

Buffers of vectored io, as `Read::read_vectored` is lent them, are views of bytes the island holds,
and the program may move what each views, as `IoSliceMut::advance` does, or swap them. Each
buffer's bytes go to the program, which hands its method a view of each (`lend_io_slices`); what it
left comes back as the bytes of each buffer and, for each element, the buffer and the run of it the
element views, or bytes of the program's own, which only a buffer that lives as long as the run
gives and the island then keeps for the rest of it. A view past its buffer, or over bytes another
views, is malformed (`Malformed::View`).

**Formatters.** A method that takes the island's `&mut Formatter` and answers a `fmt::Result`
(`Visitor::expecting`) hands the program the formatter's options. The program formats into text
with a formatter of them, and the text comes back after the answer, for the island to write where
its own formatter writes, the answer an error where that write fails.

**Function traits.** A slot bounded by `Fn`, `FnMut` or `FnOnce` is a proxy like any, which
implements the trait and its supertraits under `fn_traits` and `unboxed_closures`, turned on in
every crate of the island. A function trait's method takes its arguments as one tuple, which the
proxy opens: each field crosses as an input of its own, and the program's forwarding calls its
function value with them, as a call of it in the program does. A call through `FnOnce` moves the
program's value into it. The async function traits stay refused: `AsyncFnMut` and `AsyncFn`
answer through a generic associated type, and `AsyncFnOnce` through a future of the program's
that no proxy can be. An island value bounded by a function trait implements it in the program
under the same features, and generic code calls it as it calls any value of the program's that
implements a function trait. Its island function takes the arguments one by one, a tuple among
them opened in turn, so that each crosses as itself: a reference to a value the island keeps
crosses as its handle, where the tuple holding it would cross as nothing. The program's method
takes the tuple apart, and the island builds it again for the call.

**Island values that name the program's types.** A method's own type parameter may be bound by
a trait that names a slot's type: `Iterator::for_each::<F>` takes an `F: FnMut(Self::Item)`, and
where the slot's `Item` is free it is a value of the program's. The island value of such a family
is generic over each slot type its bounds name, in order (`__RydshiftIslandValue<n><M0, ..>`), and
the program's forwarding names it at the slot's types, as it names the family's lifetimes. Each
island function of its methods is generic over them too, so the program hands it such a value as
it hands any generic island function a value of a slot: by an entry in that call's slot. The
island's closure takes the proxy of the slot of the call that gave the island value, whose entries
the program dispatches through that call's methods, so the island function moves the value's
entry into that slot before the table's function calls the closure (`proxy_rehome`), and moves
what it gives back of such a type into its own call's slot the same way. One lent behind a shared
reference to a tuple, an option or a result of them (`max_by_key` lends `&Option<M0>`) is lent as
that value made again of the rehomed values, for the call alone. A value of such a type
the program hands the island function later, answered by a method of another of its proxies or
lent to one, is held where the island value's types hold it: the island function first points its
own slot of each such type at the slot of the call that gave the island value (`proxy_alias`),
which then holds every value handed to it, and lends it until the call it was lent to ends. Every
other proxy of the island function is generic over those slot types (`__RydshiftProxy<k><M0, ..>`,
at its own proxy of each by default) and laid out as what it holds, so the table calls the method
at the island value's types, a value of the method's own type parameters recast to the proxy at
them and back, and a proxy at them makes and reads a value of a slot type through that type's
proxy (`Proxy::of`, `Proxy::entry`). What the function whose call gave the island value asks of a
slot type the family names (`Iterator::cmp` of an iterator whose item is `Ord`) is part of the
family, which asks it of the slot's proxy wherever the table is made, and a method whose bound
asks a slot type for a trait the function does not ask of it is left to the default. The table of the island
value holds the entry of each slot's implementations, read where the island value is given, which
the island keeps while any island value the program owns holds it: the host is told with the
first (`proxy_retain`), and lets go of it with the last, dropped or given back (`proxy_release`).
A table asks of the island's type what the family's bounds ask of it and of each associated type
below it, and of each island value its bounds fix one of its associated types to, as an
`IntoIterator`'s iterator fixes `Iterator::Item` to `IntoIterator::Item`, whose bounds a value the
table gives of that item needs.

A bound may also name another of the method's own type parameters, which is an island value of
its own family: `Serializer::collect_map::<K, V, I>` takes an `I: IntoIterator<Item = (K, V)>`.
The program names that family only at the other's island value, so the family writes it there
(`Item = (__RydshiftIslandValue<k>, __RydshiftIslandValue<v>)`), and its table, made where the
island gives the value, is made at the island's types of each, whose own tables give what crosses
of them as their island values, and take back what the program hands of them.

A method may take several island values of the family side by side, as `Hash::hash_slice` takes
`&[Self]`. The program's slice holds entries, so the table lends a slice of one as the value where
it is, however the program holds it (`slice::from_ref` of one it was lent), and copies the island's
value of each of several into a vector the call is lent as a slice, which the program can hold only
by value. Where the call may change them, through a mutable slice or a shared one of a type that
may hold a cell, each copy is written back over its value as the call ends
(`island_values::Gathered`). Nothing else reaches the values while the call has them, as the
program's borrow of the slice lets nothing else. Whether one of the family's island types may hold
a cell is decided on the type the family names, so one generic over a slot type is written back.
A family's binding binds the types of its siblings' island values too, for a method of no value
the program calls on one of theirs, as `Self::labels(&keys)` of the keys a serializer collects.

A provided method is forwarded like any, since the program's record holds the one its impl
overrides. One whose own bounds on the slot do not hold (`Iterator::is_sorted` where the item is
not `PartialOrd`) is left to the default: no code can call it, the function included. So is one
whose bound only an impl that an island runs meets (`Iterator::max` where the item's `Ord` reads
through a raw pointer and cannot be an island function): translated code has no such impl, and the
island orders what it walks by the default, unless an impl outside the standard library overrides
the method, whose own code the default is not. A bound of
the method's own type parameters is the caller's to meet, and is not what decides it, except where
it asks a slot's proxy for a trait the proxy does not implement (`Iterator::partial_cmp` of an
iterator whose item's proxy is not `PartialOrd`): the proxy implements its slot's traits and no
other, so no code can call that method either. One whose bound asks a type that names none of the
method's own type parameters for a trait at them (`Iterator::eq::<J>`, whose `Self::Item:
PartialEq<J::Item>` asks the item) is left to the default as well, which compares through the
proxy's forwarded methods as Rust's default does. The program's half would need an impl of the
trait for that type at the island value: for a slot's type the orphan rule forbids it (`impl<T>
PartialEq<Island<T>> for T`), and generic code in the island cannot show that `J::Item` is the one
type the bound is met at, to hand the program a value of its own instead. An island value's
method with such a bound (`partial_cmp::<J>` of an iterator the island gave) is left to the default
for the same reason: the table's generic code cannot show the island value's item comparable with
`J::Item`. One whose bound pins a type parameter of its own to a part of what a slot fixes
(`Iterator::unzip`, whose `Self: Iterator<Item = (A, B)>` makes `A` the first of a slot's pairs)
is left to the default too: that parameter is the slot's type, which no island value stands for,
and the proxy's method, bounded by the trait at `A`, cannot show a table made at the slot's type
that `A` is it. A provided
method whose output names a type only the trait's default can build, as `Iterator::map` gives a
`Map<Self, F>` that only `Map::new`, private to `core`, makes, is left to the trait's default in the
island: the proxy can neither build that output nor reach the default from an impl that overrides
it, and an override of such a method can build no value of its output either, so it never returns.
A provided method unstable under a feature the crate does not enable (`next_chunk`, `provide`) is
left to the default too: no type of the crate overrides it, and the standard library's own
overrides compute what the default computes. So is `Eq::assert_receiver_is_total_eq`, which does
nothing in every impl and which rustc warns against overriding. An island value's provided methods are chosen the
same way: one whose output only the trait's crate builds, or whose bound fails for what the
family fixes, is left to the default. A bound on an associated type the family fixes to a type of
its own, an island value of another family among them, is answered by the trait solver, and an
associated type that is an island value, or a slot type the family names, whose type in the
island is the slot's proxy, can equal no tuple or reference (`Iterator::unzip` on an iterator of
island values), nor a type that holds one a type of the method's own. A method whose own type
parameter is bound by a trait at an island value of the family's or of a sibling's (`for_each` of an
iterator of them, `collect`, `partition`, `sum`) is left to the default as well: the table holds
the island's own values, which the proxy of that parameter, taking the program's island values of
them, does not take.
The island does not run such an override, which panics or never ends where Rust would run it, nor
the program's own override of a method whose bound asks another type for a trait at the method's
own type parameters, or pins one of them, where it runs the default: no proxy can, so these are the behaviors of the program's
types a generic island function does not reproduce.

## What is refused

A bound that no proxy can implement is still refused, at its parameter: a trait with an associated
constant, which an impl states before any value exists and the program's type is not known when
the island is compiled, and a const parameter, which no value stands for. A function generic over
a constant is an export at each instance the program makes of it instead, named at its arguments;
where the island cannot name one of those, as a closure's type or one a function declares, the
instance is an export at its constants alone, each type parameter a proxy, and the binding picks it
by its constants (`Instance::proxied`). A parameter bounded by
`'static` alone takes a proxy with no impl beyond its auto traits. A proxy is `Send` and `Sync`,
since the island may move it to a thread; a thread the island spawned that calls one aborts,
saying why, as one that reaches an error of the program's does (`host-errors.ts`).

## What is built

Host proxies for slots, free associated types among them, in both back ends and their runtimes
(`island/proxies.ts`, `IslandProxies.swift`): `fixtures_islands::island_generics` and the
testground's `crossed_generics`, the island values a proxy hands `island_value_generics` and
`crossed_value_generics`, a method handed a value that borrows `island_failures` and
`crossed_failures`, and for function traits `island_closures` and
`crossed_closures`. A proxy's generic methods hand the program island values: the
driver writes their families into the crate (`proxies/values/`), analyses it again with them, and
writes their island half into the island's copy (`Position::IslandValues`); the registry is
`wire/island_values.rs`. A slot whose bounds no proxy implements is refused with why (`Unproxied`):
a generic associated type, an `async` method that is not left to the default, a method's own const
parameter, an async function trait, and a trait only the compiler implements. A bound for every lifetime on an island value, as `FnMut(&Item)` is, names
each lifetime it binds `'__rydshiftb{n}`: the island value's impl of the trait declares them,
after the family's, and so does each island function of the impl.
