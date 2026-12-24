# The IR

The standard layout item family includes `Layout::array`; a back end receives the element layout
at its layout site and the element count as its value operand.

`rydshift_ir`: the contract a back end implements, and island selection.

## `rydshift_ir/`

The Rydshift IR, the contract a back end implements, and island selection.
Every site that may panic carries where Rust reports the panic (`symbol.rs`: `PanicLocation`,
`CallerLocation`, `Crate::source_files`; `Call::caller` where the callee is `#[track_caller]`,
and the `caller` of a checked operator or index), which the driver computes as rustc's
`span_as_caller_location` does (`resolve/spans.rs`).
Stable Rust: it knows neither rustc nor any output language, and depends on `serde` and on
the text of `rydshift_island`'s sources.
  - `src/`: the IR at the crate's root. Owned data, independent of rustc and of any output
    language. `std_item/` holds the std library's items as enums, one file per family;
    functions whose operands and environment say everything, including `std::process::id`,
    in-place ASCII case conversion, and the checked and unchecked UTF-8 constructors, are library items whose target runtime
    supplies their operation;
    compiler hints are their own family: `black_box` preserves its operand and `spin_loop`
    permits an output target's processor hint without changing program state;
    `std_item/ownership.rs` says what each can drop inside the library. A type's parts are
    interned, as rustc's are (`types/interned.rs`): a `Ty` or a `Tys` is a handle on the one node
    the process holds of that type or list, so every place that names a type shares one tree,
    two handles are equal exactly when they are the same node, and each node keeps the hash of
    what it holds, so a table of types orders the same in every run. A type is substituted
    by one walk, `Type::replaced` and `Type::with_parameters` (`types/replace.rs`), which every
    back end uses, so a projection, a function's types and a trait object's are reached as the
    rest are; `Type::with_arguments` and `TraitRef::with_arguments` substitute const parameters
    beside type parameters, wherever a type names one, which code that puts a trait's or an
    impl's arguments in place of a declaration's uses so that the result compares equal to what
    the driver resolved. A `TraitRef` holds the trait's arguments after `Self` in declaration
    order, each a type or a constant (`GenericArgument`), and a projection's the associated
    type's own after them, so `Packs<4>` and `Packs<8>` are two traits and `Self::Buffer<4>` and
    `Self::Buffer<8>` two types; the constants an impl gives its trait, which a default method is
    handed, are its trait reference's (`TraitRef::constants`). `pattern.rs` retains a never pattern as an explicit pattern whose condition is
    always false. A type of the crate's lists the projections its fields name (`Adt::projections`,
    as `Fuse<I>` names `<I as Iterator>::Item`), and a `Type::Adt` holds each, normalized where
    the type is named, after its type arguments; a field's type at a value's arguments is
    `Adt::field_type`. A `TraitObject` holds its trait's arguments after `Self` beside the
    associated types it fixes, so `dyn Convert<u64>` and `dyn Convert<u8>` are two types. An ADT
    type also carries its const arguments, including parameters and structural constants, so
    drop glue and witness selection preserve the instantiation being handled. An `ExpressionKind::Adt` or `Constructor` with a destructor carries
    the proofs of its `Drop` impl's bounds and the layout site captured where the value is built,
    and every `ExpressionKind::Adt` the proofs of the bounds its type declares, at the arguments it
    is built at. A `GenericParam` says whether a value of it may need drop glue and whether its
    item may observe one as itself (`value_observed`) rather than only call it. A
    `GenericParamId` names the item that declares it (`ParamOwner`): an item of the crate or of
    a crate it links by its symbol, any other item by rustc's hash of its path, and a stand-in a
    back end makes for what no item declares by what it stands for. A parameter of another
    item's declaration that the IR holds beside the code that calls it, as a provided method's
    of an iterator trait (`ProvidedCall`) or a callee's in the declared form of a proof, is
    never one of that code's own of the same index and name.
    `host/` is what the
    platforms provide, a module per platform (`web.rs`, `swift.rs`): `HostCall` and `HostType`
    are an enum of them, and each back end matches its own. A host character conversion carries
    one Unicode scalar between Rust `char` and a platform string or Swift `Character`. A crate
    lists, for each closure and function value of a generic function a worker's message may
    hold, the instances of the function it makes, each with its key and the call that makes it
    (`host/web/workers.rs`: `ClosureInstances`, `ValueInstances`), and the same of a linked
    crate's generic functions, matched by item path (`LinkedClosureInstances`,
    `LinkedValueInstances`). Only what has code is listed (`reach/instances.rs`): a function
    that failed to translate, after it was found to make such a value, is left out, and so is
    an instance whose call names an item that failed or that only an island runs.
    An associated type's declaration lists the bounds it declares of its own parameters
    (`own_bounds`), and a proof by a bound of the type (`ProofSource::AssociatedTypeBound`) the
    proofs of those at the arguments its use gives them, of which an impl's record of the bound
    is made, with the constants its use gives the type's own const parameters.
    A constant generic code computes under `generic_const_exprs` is an `ExpressionKind::Computed`:
    the key of the body its module keeps (`Module::computed`, `Crate::computed_constant`), a
    `call::ComputedKey` of the item the body is nested in, the body's path and the arguments it is
    given as typed values, and what the naming code gives each const parameter of the item the
    body is written in. A constant built of parts and a computed array length are compared and
    hashed by a `call::ConstKey`: that computed key, or rustc's spelling of an evaluated value.
    One that reads a type parameter is
    an error where the item is at another type, as only that item is handed its layout.
    A call's `Proof` keeps both its selected concrete trait reference and, when it is handed to a
    generic callee, the callee's declaration-form reference. The latter preserves representation
    decisions that depend on whether a trait argument was declared as a type parameter. It also
    keeps the selecting item's overflow decision for standard operator records.
    Each step through supertraits a proof's source takes is a `SupertraitStep`: the trait it reaches
    and its place among the supertraits of that trait, which a trait may have at several arguments.
    A proof the driver meets again inside itself, as a supertrait of a trait that bounds a blanket
    impl of its own reaches it (`impl<T: Sub> Super for T` where `trait Sub: Super`), is
    `Recurrence::Enclosing`: its record is the enclosing proof's, and it carries what chooses its
    impl but no supertraits. It is made where it is met, never reused from elsewhere.
    A `Proof` is a handle on a shared `ProofNode`: a bound met again inside the proofs of other
    bounds, as typenum's `UInt<U, B>` meets `U: Unsigned` through its own impl's bound and again
    through its supertrait `Sealed`'s, is one proof, so the proofs of `n` levels are `n` nodes,
    not `2^n`. A clone shares the node and a change copies it first (`call/proofs/`). Within
    `shared::sharing`, which the plugin request and a kept library are written and read in, a
    shared proof or interned type is written whole once and each later time as the number it
    was written as (`shared.rs`). A
    walk over the proofs a proof holds remembers the places it met (`Proof::place`), as
    `map_types` and `references` do, or it walks each shared proof again at every place.
    A call of a method of a trait of the crate's on a trait object holds, after the proofs of the
    method's own bounds, the proof at the call's types of each function-trait bound the trait
    declares on one of its parameters (`Call::proofs`): what a back end that holds a value of the
    program's as the function made of it, where generic code made the object, reads the value by.
    A shared borrow of a trait object, or of a reference to one, is the object's own expression.
    A `&mut` of a trait object a box or a variable holds is a `Borrow` of that place, and one of a
    place that holds a reference to an object borrows the reference, which another may replace. A
    reborrow of a `&mut dyn` is the `&mut` it reborrows. A local is typed as Rust types it.
    A function type says what a value of it owns (`Captures`). A function pointer's is
    `Captures::Pointer`, apart from a function item's and a closure's, as a back end may hold a
    pointer beside the address Rust compares and casts it by; a pointer handed where the standard
    library takes a callable, a parameter of a type parameter bounded by a function trait, is
    marked `CoercionKind::PointerFunction`, the function it holds. A raw pointer is
    `Type::RawPointer`: `&raw` and a reference made a pointer are a `ReferencePointer` coercion
    of the borrow, and a dereference reads through a `PointerReference` coercion of the pointer,
    so a back end that expresses `Need::RawPointer` holds a pointer as the reference it was
    made of. Where the crate is built with Rust's checks of undefined behavior (`ub_checks`, on
    with debug assertions), the coercion's `NullCheck` is what rustc's `CheckNull` refuses of a
    null pointer, as a panic that cannot unwind, at its location: a reference made of it, or a
    place read, written or moved of a pointee not zero-sized, with the layout generic code learns
    that size from. A raw borrow and an unsized pointee are never checked. A
    variable that pointers are made of places in while the function assigns those places, or what
    holds them, says which in its `Storage` (`places/storage.rs`), and each value moved out of one
    is a `Relocated` coercion or binding: a back end whose pointer to a place is the object in it
    keeps that object there and moves its contents. A pointer to a trait object, a slice or text
    cast to one to a struct that holds it in its last field is a `Wrapping` coercion: each struct
    on the way, outermost first, with the value of each other field, which takes no bytes, and its
    destructor, and a slice's element layout; the struct is made around what the pointer points
    at and lies where that does.
    A web
    feature-token conversion carries the token's Rust shape so an inbound proof can be rebuilt
    while outbound conversion erases the proof from the platform value. A web union records
    the tests WebIDL's conversion of a value to a union makes for each variant, read off the
    type it holds: a nullable or nested union variant has several, `UnionTest`'s declaration
    order is the order WebIDL checks them in.
  - `src/backend.rs`: `Codegen`, the trait an output language implements: what it can
    express, the files it transpiles each crate to, and `Capabilities`: the needs its language
    expresses and what it does with the rest, and the platforms whose bindings it reaches
    (`hosts`). A back end with islands describes the targets
    rustc compiles them for and how (`IslandHost`, `IslandTarget`: the triple, its pointer
    width, which the driver holds to rustc's, the target of rustc's it widens where rustc has
    none by that triple, whether the standard library is built, and the
    crate type, flags and file of a library's island and a binary's), says where in the
    output the island goes (`GeneratedCrate::island_file`), and checks a built island before it is
    kept (`Codegen::check_island`). Thread needs describe operations and state that require
    concurrency. Error values such as channel errors and `AccessError` do not carry that need by
    themselves.
  - `src/island/`: what classification reports and what is selected from it, given what
    a back end expresses. `home.rs` is where the IR has an island function compiled.
    `select/` decides which items are set aside and which of them an export reaches
    (`kept.rs`: the types whose values stay in the island; `build.rs`: what the island's
    build is told: the records the exports reach, through those each record reaches, each
    into the crate that writes it); `shim.rs` writes the exports as Rust, and the codec of each
    struct and enum that crosses, in a module of its own beside them; `manifest.rs` is what the
    analysis hands the island's build, the records included, which the island's session writes
    out once the build has merged in what other crates write into the crate.
  - `src/plugin/`: the contract between the driver and a back end: one request on the
    plugin's standard input and one answer on its standard output, each JSON, with the
    build's options (`Islands`); `serve` is a plugin's `main`. A crate crosses without the
    crates it links (`Crate::unlink`), which the plugin reads from where each was kept
    (`Crate::relink`), so a link file is never written twice. A plugin is built against one
    `rydshift_ir` (`IR_VERSION`), and the driver runs only one built against its own.
    `conformance.rs` is what a plugin tells the conformance runner of its output.
    `rydshift_kotlin/` and `rydshift_csharp/` are the smallest plugins there are: each answers
    its capabilities (no need expressed, no islands hosted, no platform called) and refuses
    every crate, island and package it is asked for, until its back end is written.
  - `src/held.rs`: what a session keeps of its own items once it has written their bodies out
    as each resolved, which the passes after resolution read in place of the bodies.
  - `src/link/`: what a crate hands the crates that link it: its modules and items, where
    its spans are, the key of each item (rustc's hash of its path), what cannot be
    translated in it, where its generated code is and how its island is built. `held.rs` writes
    its items as records beside the file a crate that links it reads first, their types and
    proofs pooled (`shared::pooled`, `shared/pool.rs`), and its functions' bodies in a file of
    their own, which shares its values within itself; `store.rs` reads a linked crate's items
    where they are named (`LinkedItems::item`, `LinkedItems::extras`), or all of them for a back
    end (`LinkedItems::load`); `BodyWriter` writes the bodies as a session resolves its items,
    and `restore_bodies` gives them back for the crate's generation. A crate that links it reads
    each function as `Code::Declared`,
    and reads the summaries the library carries (`reach::units`, `CapacityReads`,
    `isolation::digests`, `island::home::island_symbols`, its opaque and bound types) in place
    of the bodies and of a walk over every item; only the generation of the crate itself reads
    its bodies (`link::read_crate`).
  - `src/translation/`: the translation decisions a build configures, read once into typed
    `Settings`.

`StdTrait::UnwindSafe`, `StdTrait::RefUnwindSafe`, `StdTrait::Freeze`, `StdTrait::Tuple`,
`StdTrait::FusedIterator`, and `StdTrait::TrustedLen` are marker traits represented without a
run-time record. The unwind-safe traits, `Freeze`, and `Tuple` are selected through rustc's
known items, while the iterator markers are selected by their core paths.
`StdType::AssertUnwindSafe` is the
one-field standard type; its constructor and field remain explicit in the IR so a back end can
preserve its dereference, callable, formatting, default and future behavior.
`StdItem::Layout` names the standard memory-layout queries and `StdType::Layout` their size and
alignment result. A trait-object coercion carries its concrete `LayoutSite`, preserving the
dynamic metadata that `size_of_val` and `align_of_val` read after unsizing.
A value whose type ends in an unsized one inside structs, tuples, cells, locks, a
`ManuallyDrop` or a buffered stream is measured by its tail: the driver reaches the tail through
each type's last field (a `StdField` where a standard type holds it: `CellValue`,
`TransparentValue`, `StreamInner`), measures it with `Layout::for_value`, and wraps that in one
`LayoutFunction::Enclosing` per type around it, outermost last, each handed the offset rustc gives
the type's last field, its alignment without the tail and the alignment its `repr(packed)` caps the
tail at. The runtimes lay the tail as Rust's `size_of_val` does (`enclosingLayout`,
`RustLayout.enclosing`). A `Path`, an `OsStr` and a `CStr` are measured as bytes, their length.
Generic code handed the layout of such a type, unsized, cannot walk it, so the `TypeLayout` of
an unsized type carries its `UnsizedMeasure` (`layout/measure.rs`): the same steps to the tail,
by field, tuple position or `StdField`, the same prefixes, and what the tail is (an object, a
slice of elements of a layout, text or bytes). TypeScript writes it as the layout's `measure`,
`Layouts.measuring`, which `layoutOfValue` reads; Swift as the layout enum's `measured`, which
`RustLayout.ofValue` calls and which walks the value with `Mirror`. Swift's runtime future is a
`dyn Future` as it is, and the coercion lays it out (`Future.laid`) with the layout of what it was
made of.
The standard conversion errors are distinct IR types, including `TryFromCharError` for a checked
conversion from `char` to an integer and `CharTryFromError` for one from `u32` to `char`.
`MaybeUninit::new`, `Box::new_uninit` and `Box::write` are explicit standard items. Back ends
may erase their storage wrappers, but keep the distinction that an initialized value inside
`MaybeUninit` acquires no drop glue.
`StdType::ControlFlow` uses result-shaped argument order: `Continue` is the success value and
`Break` is the failure value. Its constructors are the corresponding result constructors.
Standard enums whose runtime values carry a variant tag use `TaggedVariant`, including `Poll`,
`Bound`, `Cow`, `TryLockError`, `IpAddr` and `SocketAddr`; each variant records its tag and
whether it has a payload. A `Cow` of `str` is a `Cow` like any other, whose arguments are `str`
and `String`. An `IpAddr`'s arguments are its two addresses, and a `SocketAddr`'s its two socket
addresses, what each variant holds. The functions of `core::net` are `NetFunction`, each a call of
the runtime's named after its type (`NetType`); its impls between types, a `From` between the
addresses, their bits, their arrays and their sockets, and an `IpAddr` compared with one
version's address, are `NetConversion` and `NetComparison` (`std_item/net_conversions.rs`). A method of
`io::Write` on a handle of a standard stream or its lock is `IoFunction::Write`, the stream read
from the writer's type; on any other writer it is `StdTraitMethodName::IoWrite`, called through
the proof of the writer's `StdTrait::IoWrite`.
