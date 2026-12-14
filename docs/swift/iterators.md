# Loops and iterators

## Loops

A `for` loop (`body/loops/`) is Swift's own over an array's or a vector's elements or a boxed
slice's, a loop over the integers of a range the runtime's `Integer` steps, or one over what an
iterator's `next` gives: the impl's of an iterator of the crate's or a bound's, reached through any
`&mut` or box of it, and otherwise the runtime's, a box of one and the places a `&mut` of a slice
lends included. One over values with glue (`loops/owned.rs`) steps an iterator the loop owns, which
its scope drops once the loop ends, as a panic unwinds and on each way out, and each item is owned
by the body it runs. What a parameter's, a closure parameter's or a loop item's pattern binds is
owned inside what owns the parameter, so it is dropped before what the pattern leaves of it
(`owned.rs`'s `owning_layers`). Arrays and vectors given up to such a loop are runtime-stepped,
while element, place and integer loops borrow or hold only values with no glue; a glue-bearing item
or iterable therefore always enters the owned path.

## The standard library's iterators

Every iterator of the standard library is a subclass of the runtime's `Iter` of its items. An
iterator whose concrete class is observable through `Debug` keeps that class as its generated type
(`Peekable` does too), while other iterators are written as `Iter`. Their `Debug` is Rust's
(`iter/Debug.swift`): a `Zip` of two `TrustedRandomAccessNoCoerce` iterators writes `Zip` alone, as
rustc's specialization decides of the concrete types (`ProofSource::OpaqueZip`), and a `Fuse` of a
`FusedIterator` keeps it once it ends (`fuseFused`); an integer range is the runtime's `RustRange`,
and `start..` its `RustRangeFrom`, which steps on as the crate checks overflow, each its own
iterator), an object. A `&mut` of a replaceable iterator is the object; one of a nonreplaceable
adapter is a `MutRef`, whose value an iterator call reads so assignment can still replace its place.

## Ranges of values

A range of anything else is a value of the runtime's that holds its ends (`ValueRange`,
`ValueRangeInclusive`, `ValueRangeFrom`), and generic code uses that value form because a type
parameter supplies no concrete stepping operation. A range of integers or `char`s handed to generic
code that holds a range of its parameter crosses the call as its ends, an inclusive one with what
stepping it left, and back as the runtime's iterator of them; a `&mut` of one crosses as a place of
its ends (`crossed/adapters.rs`, `ops/RangeCrossings.swift`). Where a bound makes the range an
iterator, as `Range<T>: Iterator`, a `for` loop over it and its iterator methods step it through
that bound, whose witness steps the ends as the runtime's iterator does (`IteratingValue`,
`iter/IteratingValues.swift`).

`MaybeUninit<T>` is an optional storage slot, while `Box::new_uninit` and `Box::write` make and
initialize the runtime's box without observing the empty slot. `Box::leak` borrows the box itself
for good: a `MutRef` of its `value`, the object where a `&mut` is one, a `MutSlice` of a boxed slice
and the `Owning` of a boxed function.

`..end`, `..=end` and `..` are `RustRangeTo`, `RustRangeToInclusive` and `RustRangeFull`
(`ops/RangeValues.swift`, `ops/RangeTo.swift`), each with the impls Rust derives for it, which index
slices, vectors and text, drain them and bound a B-tree's `range` as Rust's do (`calls/ranges.rs`,
`calls/indexing/ranges.rs`, `calls/trees/range.rs`); each adapter and consumer is a method of it
(`calls/iterators/`).

## Iterators of the crate's

An iterator of the crate's, or one a bound hands in, is stepped by its witness of the runtime's
`IteratorWitness` where the standard library holds it (`Stepped`, and `Borrowed` behind a `&mut`).
Its `DoubleEndedIterator` and `ExactSizeIterator` witnesses select capable holders independently or
together, preserving `next_back` and an overridden `len` for both owned and mutably borrowed
iterators.

Every `IteratorWitness` and `IntoIteratorWitness` drops a value it steps or makes one of through
`_dropValue` (`IteratingAs` by the iterator's own `drop`, a borrow's not at all), and a crate impl's
witness is an `IteratorImplWitness`, whose `_dropItem` lets Rust's default `nth`, `count` and `last`
drop what they pass over, the holders forwarding `count`, `last`, `fold`, `try_fold` and `for_each`
to it, and a holder that owns the iterator the provided consumers of one closure (`any`, `all`,
`find`, `position`, `find_map`, `reduce`, `max_by`, `min_by`), which Rust's `&mut I` forwards none
of (`iter/OwnConsumers.swift`), so the runtime's consumers call an impl's own where Rust's do. Its
`DoubleEndedIterator` witness requires `rfold` and `try_rfold`, which the double-ended holders fold
from the back through.

An impl's `fold`, `rfold` and `for_each` take the witness's ordinary closure rather than the
caller-located callable convention of unconstrained generic functions, and its consumers a plain
throwing one (`items/folds.rs`), so defaults dispatch through its override, and a call of one hands
its closure the same way. An impl's nightly `try_fold`, `try_for_each` and `try_rfold` similarly
take the witness's plain throwing folder and represent their `Try` result parameter as
`Flow<Accumulated, Stop>`; `Try::from_output` makes `.proceed`, so short-circuiting defaults
dispatch through the override. A call of `try_find` or `try_reduce` is the runtime's of the `Option`
or `Result` it gives (`iter/TryConsumers.swift`), a `ControlFlow` being held as a `Result`.

Every other provided method is a requirement of the runtime's `IteratorProvidedWitness`,
`DoubleEndedProvidedWitness` or `ExactSizeProvidedWitness` (`iter/Provided.swift`), declared as the
back end lowers a trait's method: generic at the method's own type parameters and the witness of
each bound the trait declares it with, then the glue of each own type parameter and the caller's
location. An impl's own of one meets it through a member in that shape built from the trait's
declaration at the impl (`items/impls/adapted.rs`), and its witness's `owns` names the methods it
writes. A call through a bound asks `owns` and calls the requirement where the impl writes one; else
the impl's own of a method the default reaches, as the default reaches it (`ne` through `eq` and
`eq_by`, `lt` and its kin through `partial_cmp` and `partial_cmp_by`, `cmp` through `cmp_by`,
`is_sorted` through `is_sorted_by`, and the keyed ones through `map`), whose comparison or closure a
helper of the runtime's makes (`iter/ProvidedDefaults.swift`), handed the location in the standard
library where the default calls it (`ProvidedMethod::reached_at`), which one that tracks its caller
reports; else the standard library's (`calls/provided/`). The runtime's `nth` and `nth_back` reach
an impl's own `advance_by` and `advance_back_by` the same way. A method of `&mut self` called on an
iterator of the crate's or a bound's is handed the iterator itself, so its holder behind the borrow
runs the impl's own consumers (`reachesOwn`, `iter/BorrowedCapabilities.swift`); one that takes
`self` through a `&mut` reaches only what Rust's `impl Iterator for &mut I` forwards. The default of
each requirement is never reached.

An impl's own `try_find` and `try_reduce` are short-circuiting folds the runtime's holders carry, as
`try_fold` is, their result `Residual::TryType` the flow of the same stop. An impl's own
`try_collect` gives `<<Item as Try>::Residual as Residual<B>>::TryType`, which Swift cannot relate
to the concrete type an impl of a concrete item gives without generic associated types: its member
hands the impl's method the requirement's witnesses through bridges that read the same values at the
impl's types, and casts what it gives back (`result/TryBridges.swift`), by `unsafeBitCast` between
types Rust's typing makes identical.

Generic code bounded by `Try`, `FromResidual` or `Residual` is handed their witnesses
(`result/TryWitnesses.swift`), the standard library's impls of `Option`, `Result`, `ControlFlow` and
a `Poll` of a result among them, and `Try::from_output`, `branch` and `FromResidual::from_residual`
call them, the last handed its location, which `Result`'s reports what it converts at and an impl
that tracks none drops; in a short-circuiting fold an impl writes its own of they are the runtime's
flow, and so is `?` on the fold's result.

## What consumes an iterator

A `&mut` of a standard one that a method takes by value is the runtime's `ByRef`, as Rust's `impl
Iterator for &mut I`; a box or a `&mut` of another iterator handed to generic code is witnessed by
`Box.Iterator` or `MutRef.Iterator`, or by `LentIterator` where the `&mut` is the object it borrows,
as that of a box is, which hand what Rust's impls forward to the reached iterator's impl and run
Rust's defaults for the rest (`witnesses/forwarded.rs`), and a `dyn Iterator`'s own impl is the
runtime's `IteratingAs` of its `Iter`; and what is only `IntoIterator` is made one as its impl makes
it (`receivers.rs`); `collect` gathers into the standard library's types (`collect.rs`), and `sum`
and `product` into numbers, durations and options and results of any type that is `Sum` or
`Product`, nested or of the crate's, whose own impl the innermost is made by (`accumulated.rs`);
each drops its iterator as its fold ends or unwinds, and the total a `None` or an `Err` ended, as
Rust's do.

A standard iterator's `Clone` is the runtime's witness of the class its Rust type makes it
(`witnesses/iterators.rs`, the runtime's `iter/Clones.swift`), at the witnesses of what its impl's
bounds clone, each iterator it adapts held as an `Iter` of its items, which `IterClone` narrows to
the class it is; a closure it calls is itself where it holds nothing a clone copies, and is refused
otherwise. Result and exact-chunk iterators, string match iterators, and hash and tree set operation
iterators preserve their remaining position and any peeked item in the cloned runtime class. `cycle`
is the runtime's `CycleIter`, which runs the iterator, then clone after clone of the one it cloned
as it was made.

An iterator of items with glue is made with their drop (`Iter.dropping`), which the runtime's
methods run wherever Rust's drop an item they pass over, reject or replace, and an owning one runs
on what it still holds as it drops; every runtime iterator has glue that calls its `drop`, including
an adapter whose closure and a witness-made iterator are absent from its visible IR arguments. A
scan is handed the drop of its state, and lends a runtime object as that object. Each adapter's drop
is what it adapts', and a method drops a closure argument before the iterator it consumed, once it
is done and as it panics (`calls/iterators/mod.rs`).
