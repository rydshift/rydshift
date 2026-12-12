# Operators, patterns, ranges and numbers

## The `?` operator

`?` reads the shape of what it is applied to from its type, a `Result`, an `Option` or a `Poll` of
either, converts a result's error through the `From` witness Rust selected, and gives back the
residual the function returns (`body/coercions/tries.rs`). A user-defined `Try` keeps rustc's
desugared match. Its `ControlFlow` uses `RustResult`, with `Continue` as success and `Break` as
failure, including its `?` branching.

## Patterns

An `if let` chain and a match guard containing one lower as ordered pattern tests and bindings; a
failed test leaves the branch or arm before later tests run (`body/patterns/matching.rs`). A local
with glue declared without its value is an optional whose flag starts false.

A whole-value `ref mut` binding uses the same pattern-place path as a destructured mutable binding,
producing a `MutRef` while its initializer remains owned for the binding's scope; meeting it in
direct whole-binding lowering is an internal diagnostic. A deref pattern runs its `deref` once the
tests before it hold (`patterns/derefs.rs`). Deref patterns in an or-pattern run one alternative at
a time until one matches, returning that alternative's bindings through its staged result
(`patterns/alternatives.rs`). Rust accepts a slice rest only as `..` or a binding of `..`; any other
rest subpattern in the IR is an internal diagnostic (`patterns/slices.rs`). Patterns of the standard
library's hidden assertion kind compare the `StaticString` used by failed assertions with the
spelling of its variant (`body/adts/standard.rs`). A pattern may move a part with glue from a local
or an owned box, whose ownership is tracked; rustc rejects that move from a borrowed or indexed
place, so any other such place in the IR is an internal diagnostic (`body/patterns/matching.rs`).

A built-in dereference reaches the back end only for a reference, box, or trait object; overloaded
`Deref` and `DerefMut` have already become calls returning a reference, and an item with a raw
pointer is set aside before Swift sees it, as Swift expresses no `Need::RawPointer`, so other read
and write dereference forms are internal diagnostics (`body/references.rs`).

## Operands

Operands evaluated before one that leaves early are held in optionals. A jump or panic drops those
operands before the scoped temporaries made while evaluating the later operand. Their storage is
declared before lowering the later operand, so cleanup generated inside a nested expression reaches
it. An operand live across a suspension is lifted in that holder, whose active unwind handler drops
it when the future is cancelled (`body/operands.rs`). An operand that nests many expressions one in
another is held in a constant of its own first, as Swift's parser takes source nested no more than
256 deep.

## Ranges

A value the standard library takes as `impl RangeBounds` that is no range of the runtime's is its
`RangeView`, asked its ends as Rust's are and dropped once they are checked, as `slice::range` drops
what it takes (`ops/RangeView.swift`).

A vector splice checks its range, then makes its replacements an iterator, which the `Splice`'s drop
puts in as Rust's does: into the places left, then into as many more as the iterator's hint says are
left, reserved as `move_tail` reserves them, then the rest gathered; past the end by `extend`
(`calls/vecs/spliced.rs`, `vec/Splice.swift`). Vector, deque and text drains and vector splices
consume that same view, so crate-defined and generically bounded ranges use their selected witness.
A resolved call reaching any of those operations without runtime slice bounds is an internal IR
error. Every resolved `RangeBounds` trait method is dispatched through its witness.

B-tree ranges read both ends from the view and drop it before checking or searching, including when
reading an end panics. Bounds of a type different from the stored key search the same tree shape
after each stored key is viewed through its selected `Borrow` witness. A range's `contains` compares
an end to its item and its item to an end through the two selected `PartialOrd` witnesses, including
when those types differ. A crate impl that writes `contains` dispatches to that method with the same
comparison witnesses the default receives.

## Conversions

A standard `From` of a value as itself is the value, and as a box, an `Rc`, a cell, a lock, an
option or a poll of it is the runtime's of it; a boxed or shared slice is one of the elements a
vector, an array or a boxed slice gives up, and boxed or shared text of the text a borrow, a string
or a box holds (`calls/numbers/held.rs`). One that clones what a slice or an array borrows, or a
`Cow` of one, clones each element by the `Clone` the impl's proof nests, as `to_vec`,
`clone_from_ref` and `from_iter_exact` call it, each at its own location
(`calls/numbers/cloned.rs`); an array of a tuple and back moves the parts, and a borrow of an option
is the option's `as_ref` or `as_mut` (`calls/numbers/shaped.rs`). A mutable view of a `&mut` is its
referent's `AsMut`, or for `BorrowMut` the reference itself (`calls/views.rs`). A box of an iterator
of the crate's is the runtime's `Boxed`, which forwards what Rust's `impl Iterator for Box<I>`
forwards and takes the defaults over its `next` for the rest.

Standard numeric `TryFrom` and `TryInto` calls are normalized to integer, character or `NonZero`
conversions before Swift lowering. One of the impl of every type by its `Into` of another operand is
that impl's witness (`TryFromByInto`, `calls/traits/conversions.rs`).

## Numbers and time

Every function and closure throws a `Panic`, and integer arithmetic that Rust checks is the
runtime's `Integer<T>`.

A numeric type's method is the member of the runtime's `Integer<T>` or `Floating<T>` that Rust's
name is in camel case (`calls/numbers.rs`), and a float's math that Rust asks the C library for is
the runtime's port of Rust's own `libm`, through `RustFloat` (`num/float/Libm.swift`, `num/libm/`),
the same on every platform, which `pixi run test:float-swift` holds to the toolchain's.

A literal reaches the back end only after the resolver has paired its kind with its rustc scalar
type; a mismatched integer, Boolean, character or float literal is an internal diagnostic
(`body/literals.rs`). A raw operator expression likewise reaches primitive lowering only for a
combination rustc accepts; custom and represented standard types reach their selected witness or
dedicated lowering, so the remaining operator/type fallbacks are internal diagnostics
(`body/operators.rs`).

A `NonZero` is the integer it holds, in both back ends, and its methods the integer's
(`rydshift_ir`'s `std_item/non_zero.rs`, `calls/non_zero.rs`). Through a bound, its `|` and `|=` are
the integer's witnesses, and its `-` the runtime's `Integer<T>.NonZeroNeg`, which checks at the line
of `NonZero`'s impl, as that impl tracks no caller. A `Wrapping` or a `Saturating` is the integer it
holds too: built, read at `.0`, written there and matched as the integer itself, written, compared,
hashed and defaulted by the integer's witnesses, its operators the runtime's `Wrapping<T>` and
`Saturating<T>` (`num/integer/Wrapping.swift`, `Saturating.swift`), whose `/` and `%` panic at the
line of their impl, and `Saturating`'s own methods the integer's methods its impl calls
(`rydshift_ir`'s `std_item/saturating.rs`); TypeScript refuses both for now.

A span or a point of time is a value of the runtime's (`RustDuration`, `Instant`, `SystemTime`),
made by its statics and asked by its methods (`calls/time.rs`), and an operator of one is its
witness's (`witnesses/operators.rs`), a compound assignment what the operator gives, as Rust's impls
assign it.

Rust's five `FpCategory` cases are represented by their variant names; `f32::classify` and
`f64::classify` map Swift's floating-point classes to those names, and patterns compare them.

## Standard functions and enums

Stateless standard functions, including `std::process::id`, lower through their library item to the
matching runtime namespace; the same call is used inside a reified function value.
`std::hint::spin_loop` lowers to Swift's unit expression because Rust gives the processor hint no
semantic effect. Patterns of tagged standard enums test the runtime enum's case property and read
its payload property after it matches; this includes `Poisoned` and `WouldBlock` of `TryLockError`.
