# Functions and closures

## Functions as values

A function generic code is handed as a value is a closure that hands it what the call chose
(`generics/values.rs`), as is a function of a constrained inherent impl (`body/closures.rs`). A
callable parameter of an impl or trait is its Swift function signature where it owns no drop glue,
and otherwise the runtime's `Owning`, which runs the captured values' Rust drop glue when the
callable is consumed. Bounds and proof slots stay aligned even where a callable or concrete bound
emits no Swift witness.

An inherent impl at given types extends the type, each function declaring the impl's type parameters
the type does not hold in their places but those it takes as functions, which the type the call
names gives. An impl at selected const arguments uses unique private member names because Swift
erases those arguments, and each call names the member of the impl Rust selected
(`items/inherent.rs`, `index.rs`); a value naming one of its functions is named at that same
concrete type, and is wrapped when its Rust reference parameter is Swift `inout`. The resolver
represents every tracked, generic or trait function value with the call or trait metadata its
lowering needs; meeting one as an unannotated item is an internal diagnostic. A standard-library
function value is likewise a resolver-made closure around its ordinary call, so meeting its call
record directly is internal. Every user function value is accepted only after its crate's definition
is linked into the resolver index, so meeting one without that definition in Swift is internal. A
generic function value instantiated with a directly represented runtime object lends it to the
callee's `&mut T` parameter as its `MutRef`.

A closure handed by shared or mutable reference to a function's callable type parameter is first
represented with its borrowed ownership, then wrapped to accept the caller locations generic calls
carry.

A function of the crate's taken as a value is the function, a method of a trait the member of the
witness its proof selects (`calls/functions/`), and a constructor a closure that builds the variant
(`body/adts.rs`).

## Closures

A closure that owns a value with glue, and a `dyn Fn…`, is the runtime's `Owning`, generic at what
it takes and gives (`lang/Owning.swift`: Swift does not compile a closure that throws `Panic` held
as a value of a generic type): its drop drops each capture it still holds, under a flag a move in
its body clears, and a call that consumes it drops what it still holds once the call ends
(`body/closures.rs`); a box of, or a reference to, a function coerced to a `dyn Fn…` wraps it in one
with nothing to drop.

A boxed array coerced to a boxed slice keeps a view of its storage, and the box's glue drops every
element of that view (`body/coercions.rs`). A safe function coerced to an unsafe function pointer
keeps the same Swift function value, since unsafety constrains the Rust call site rather than its
representation. The resolver emits function-object coercions only for callable types and the three
function traits; violating either condition in the back end is internal. An `Rc<F>` coerced to
`Rc<dyn Fn…>` keeps the allocation and its counts, mapping its place to the `Owning` the function
object holds. A pinned box keeps the same `Owning` as its box. Dereferencing a box of a non-owning
function reads or writes its `Owning.function`; moving an owning closure from its box transfers the
whole `Owning` (`body/references.rs`).

A type parameter bound by `Fn…` that may need drop is an `Owning` too (`generics/callables.rs`),
which the callee owns and drops, and so is one whose item may observe a value of it as itself
(`GenericParam::value_observed`, decided by the driver): a parameter of a type, a trait or an impl,
and a function's that it may give back to its caller, through what it returns or anything else it is
handed that names the parameter, or that it bounds by a trait beside the function traits and the
markers, as a value of the program's instantiating it is read through the `Owning` and given back as
itself. A method of an impl of a trait decides as its trait's method does. A generic type erases
such a parameter from its Swift generic arguments and stores the located `Owning` spelled by the
bound, so its fields, methods, drop glue and witnesses all use one type.

A call hands a closure with glue as itself, and any other, or a borrow of one, as an `Owning` with
nothing to drop that calls it (`generics/handed.rs`). Where generic code calls through an `Fn`
bound, an ordinary callable is wrapped at that boundary to accept and ignore the two caller
locations; a tracked callable keeps them and observes the function-trait location. Clone and copy
witnesses handed for the bound are adapted to that same located wrapper. A borrow of a callable
parameter already carrying those locations is handed on without a second adaptation. A call through a
borrow of a borrow opens each in turn (`body/closures/called.rs`).

A `&mut` of a function handed where the callee holds an `Owning`, which it may keep or give back, is
an `Owning` that reads the borrow at each call and keeps it (`generics/crossed/lent_functions.rs`,
`Owning.keeping`): the caller takes the borrow back out of what the call gives, and reads and writes
a field that holds one through it.

## Closures that are cloned

A closure whose clone copies what it holds is an `Owning` too, made by a local function of its
captures, which its clone (`OwningClone`) calls with their clones and a copy of it with them as they
are (`body/closures/remade.rs`); a copy of a tuple, an array, an option, a result, a struct or an
enum that holds one is built again around a copy of each (`body/closures/copies.rs`), and a part of
a type `Copy` through a bound in scope is copied by the witness of that bound (`CopyWitness.copy`),
which the runtime's `OwningCopy` makes again for such a closure. A `Copy` witness for a struct,
enum, or standard wrapper recursively copies its fields through their witnesses, so a self-copying
closure gets independent state. A tuple capture is cloned field by field, dropping earlier clones if
a later field's clone panics. A tuple's `Clone` witness pairs each field witness with its drop glue,
and the runtime drops completed clones last first if a later field panics (`witnesses/standard.rs`);
a call reads the closure in its place.

An iterator of the standard library's holds one it is handed (`Iter.holding`) and drops it after
what it adapts, as Rust's adapters do, and a consumer or a sort drops it once it ends
(`calls/iterators/owning.rs`); a method of an option, a result or a `bool`, which takes its closures
by value, drops one as the call of it ends, or as the method returns where it never calls it, as do
a result's `map_or_else`, `unwrap_or_else` and `inspect`, `Ref::map` and `Ordering::then_with`, and
one a result's `is_ok_and`, `is_err_and` or `map_or` never calls drops before the half of the result
it discards, as Rust drops its parameters last to first (`calls/library/called.rs`,
`calls/discarded/library.rs`). Vector methods, collection `retain` methods, map entry methods, cell
projections and replacements, condition-variable predicates and thread-local cell callbacks likewise
drop an owning closure once the call returns or panics.

An option's or result's eager fallback, or the half of a result it discards, is dropped after what
it gives back is made, and if that drop panics, what it gives back is leaked, as Rust's return value
is. `iter::repeat` and `iter::repeat_n` are handed the drop of the value they repeat, which the
iterator drops as it drops, and `repeat_n` at once where it repeats it no times
(`calls/iterators/sources.rs`). Mutable option and result methods lend a runtime object as that
object and a value-like payload as a `MutRef`; `iter_mut`, `as_mut`, insertion, and `as_deref_mut`
therefore write through the original variant. A custom `DerefMut` is called through its selected
witness with the payload's place.

An adapter Rust's `Clone` clones the closure of keeps a closure its clone makes again as its
`Owning`, so its clone makes the closure again too.

## Function pointers

A function pointer is the runtime's `FnPointer`: its function beside the address Rust compares and
casts it by, made where a function item or a closure is made a pointer, at the address the runtime's
`FnAddresses` keeps for that function at its type arguments, so a function made a pointer twice is
one pointer however generic code holds it, as Swift wraps a function value anew in a thunk wherever
generic code takes it (`body/coercions/pointers.rs`). A cast to an integer, equality,
`ptr::fn_addr_eq` and the standard library's impls (`FnPointerImpls`) read that address, a cast
truncating it to the destination width as Rust does (`body/casts.rs`). The standard library's
callable parameters and generic code bounded by a function trait are handed the function; generic
code gives back the pointer it was lent, by the address recorded against what it holds
(`generics/crossed/pointers.rs`), and a box or an assertion of a pointer is an `Owning` holding the
address beside the function (`runtime/owning.rs`).
