# Panics

## Programs that abort

A program that aborts on a panic is printed through `swift/abort/`: its runtime throws nothing but a
future's cancellation (`docs/swift-runtime.md`), so each `try` of a panic goes (a `try` says what it
covers, `Thrown`: a panic, the cancellation a resumption's reads and a machine's state methods
throw, or the platform's error), a function or a closure that throws only a panic throws nothing
(`Throws`), and a function type does too but one that takes a resumption; a `catch` of what can then
throw nothing goes, a `throw` with nothing left to throw out of ends the process, and a `let` only a
`catch` taken out read binds `_`. The conformance suite checks every fixture module so (`fixtures`'
`abort` strategy) and runs `fixtures_abort`'s binaries.

## Unwind safety

`UnwindSafe` and `RefUnwindSafe` are marker bounds and hand Swift no witness. An
`AssertUnwindSafe<T>` is the runtime's one-field value: dereferencing and calling it reach its
field, and its runtime witnesses forward `Debug`, `Default`, `Deref`, `DerefMut` and `Future` to
that field. An asserted function or closure is instead an `Owning` generic at its arguments and
result, with `Deref` and `DerefMut` witnesses of the same shape; the typed-throwing function stays
in the class's property rather than becoming a generic argument, which Swift 6.4 cannot compile.
Reading `.0` keeps that wrapper for a closure with drop glue and reads its `function` otherwise. A
mutable projection of a plain function reads the property and replaces the whole `Owning` with one
whose drop is nil, so assigning through `.0` or `DerefMut` replaces only that place. Its ordinary
field glue drops what it holds.
