# Iterators

## Iterators

An iterator is the same (`Iter.map(iterator, f)`), so generated code wraps calls where Rust chains
them; the iterator class keeps only what an adapter overrides (`next`, `nextBack`, `sizeHint`,
`len`, `drop`). Each function gives the exact class it makes (`Iter.map` a `MapIter`), and the back
end types an iterator as the class of its Rust type (`types/iterators.rs`). A `scan` keeps its state
in a runtime cell, but hands the mapping closure the object itself for an object-held state and the
cell reference for a value-held state, matching the representation of Rust's `&mut State` in either
case.

An impl of the program's that writes its own of a provided method of `Iterator`,
`DoubleEndedIterator` or `ExactSizeIterator` is called wherever Rust calls it. The runtime's
iterators reach an impl's own `size_hint`, `count`, `last`, `nth`, `advance_by`, the folds, `len`
and the consumers of one closure through the record they step it by, their defaults running through
those of the others as Rust's do, each handing the fold it reaches where the standard library calls
it (`count`'s `fold`, `advance_by`'s `try_fold`, `rfind`'s `try_rfold`), which an own fold that
tracks its caller reports. Any other, called through a bound, is the impl's own where the bound's
record has it, its record following the trait's declaration of the method (`Function::declared`):
the call hands it what the trait declares the method to take (`ProvidedCall`), and where the impl
writes none of it, its own of what the default reaches, as the default reaches it, `ne` its `eq` or
`eq_by`, `lt` and its kin their `partial_cmp` or `partial_cmp_by`, `cmp` its `cmp_by`, `is_sorted`
its `is_sorted_by`, and the `_by_key` methods its `map` (`expressions/provided/`), handed the
location in the standard library where the default calls it (`ProvidedMethod::reached_at`), which
one that tracks its caller reports, as an own `advance_by` that tracks its caller is where `nth`'s
default calls it.

Range constructors explicitly name their element type, so a hybrid pointer-sized endpoint does not
narrow the range expression to the representation of one endpoint. Array and vector `IntoIterator`
calls likewise name their Rust element type, including an empty array whose JavaScript literal alone
would infer `never`. Immutable exact-chunk iterators expose the shared-slice representation their
Rust item type names, while the runtime may populate that iterator with array snapshots. An iterator
whose pointer-sized item field crosses from the number-counted runtime is named and cloned as the
mapping adapter that performs that crossing.

## Iterators that cross

Clone records carry an overridden `clone_from` when an impl supplies one; generic calls dispatch to
it and otherwise retain the default clone-then-replace behavior. Owned deque iteration is selected
from the resolved iterator result, and the iterator receives the element glue needed to drop values
it has not yielded.

An iterator trait object remains a `Dyn` pair, including its concrete layout and vtable, and is
adapted to the runtime iterator only while an iterator operation steps it. Runtime wrappers around
any trait object, including `Weak`, keep that same pair outside the wrapper. A struct whose last
field holds a trait object, itself or through a `ManuallyDrop` or a struct whose last field does, is
the data of such a pair; its destructor, generic over that field, is handed a view of the struct
whose sized fields read and write the data and whose last field is the pair of what it holds
(`drops/glue/adts.rs`), and so is any function of the crate that declares the struct generic over
that field, as its `Deref` of `Wrap<T: ?Sized>` does (`expressions/arguments.rs`). A standard
iterator whose items cross out of the runtime is held as a mapping of the runtime's own, and its
`Debug` writes the iterator it maps (`IterDebug.crossed`, `types/iterators.rs`). A program iterator
record is adapted from the program's `usize` representation to the runtime's number counts,
including exact-mode records whose counts may be numbers or bigints. Standard iterator impls for
mutable references forward the nested iterator record one reference at a time; this preserves
generic witnesses and lets a referenced box reach the box adapter instead of being mistaken for a
concrete runtime iterator. Exact-mode pointer integers likewise narrow only when they enter a
number-counted runtime operation; a bigint beyond its exact counting range is refused.

A record of `Clone` of an iterator or a closure is a function of its namespace (`iter/clone.ts`:
`Iter.cloneMap(source, mapper)`; `Closure.cloneRemade`), handed the records the Rust type's `Clone`
impl asks for, in its order (`StdIterator::clone_parts`); a record of `Copy` of a closure or a
function is its record of `Clone`.

## Folds and short circuits

A crate iterator's `fold` takes the record's ordinary two-argument folder. Its body calls that
folder without the caller-location parameters used by unconstrained generic callables, so the record
satisfies the runtime iterator witness and Rust's defaults dispatch through it. Its nightly
`try_fold` and `try_for_each` are other record members, with the result parameter represented as
`ControlFlow<Stop, Accumulated>` (of nothing for `try_for_each`) and `Try::from_output` as
`proceed`; the runtime's short-circuiting defaults and its `tryForEachOption` and `tryForEachResult`
call them when the impl supplies them.

A call of `try_fold`, `try_rfold` or `try_for_each` whose closure gives a `ControlFlow` is the
`Result` form of it, as a `ControlFlow` is held as a `Result`, `Continue` first; so are `try_find`
and `try_reduce` (`iter/try-consumers.ts`), and the driver makes `try_collect` the `collect` of an
`Option` or a `Result` through `&mut self`, as the standard library's is. Generic code bounded by
`Try`, `FromResidual` or `Residual` is handed their records (`result/try-records.ts`): `fromOutput`,
`branch` (the `ControlFlow` held as a `Result`) and `fromResidual`, and a `Residual`'s the record of
the `Try` its family goes on with. In a short-circuiting fold an impl writes its own of (`try_fold`,
`try_for_each`, `try_find`, `try_reduce`, `try_rfold`), `?` on the fold's result,
`Try::from_output`, `branch` and `from_residual` are the runtime's `ControlFlow` instead.

A record of `Debug` of an iterator is likewise a function of `IterDebug` (`iter/debug.ts`), handed
the records of what the iterator holds, its source or its items, and writes the state Rust's type
keeps (`format/iterator_debug.rs`).

## What consumes an iterator

A function that consumes an `impl IntoIterator` (an `extend`, a formatter's `entries`) takes it
through `consume` (`iter/consume.ts`), which drops an iterator once it ends. `FromIterator` reuses
the vector and string collectors for boxed slices, boxed text and cows of slices; tuple collection
defaults each field and extends it through its own record (`iter/consumers.ts`). An option or a
result of what no standard collector makes, the crate's own collection, another option or result
or a tuple, is Rust's `try_process`: `shuntedSome` or `shuntedOk` (`iter/shunt.ts`) hands a shunt
of the payloads to the impl of what it holds, which drops what it made where an item stopped it
(`calls/shunted.rs`). Collection
`IntoIterator` calls distinguish ownership from shared and mutable borrows, so a mutable map uses
`iterMut` and an owned map still gives up its entries. A synthesized record carries item drop glue
both on its nested iterator witness and on its outer associated `Item`, so generic consumers drop
replaced items at their Rust point.
