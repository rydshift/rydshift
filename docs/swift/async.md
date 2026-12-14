# Async

## Async bodies

An async block or `async fn` is a generated final subclass of the runtime's `Future`
(`body/suspend.rs`), with its captures, the flags of what it owns and its saved locals as fields,
and an overridden `step` that saves the poll's resumption in a field of its own and switches on its
numeric state. A body of the main actor's runs its steps there: its methods are the main actor's,
and `step` reaches them through the runtime's `OnMainActor`. The body lowers as any does, with a
`Suspend` where it yields, and is split there into private methods (`body/resume/`). The resolver
nests every `Yield` inside a coroutine closure, whose lowering enables suspension; a `Yield` outside
that scope is an internal diagnostic.

A suspension records the method the next poll runs, what follows a construct that holds one is
another private method, a loop that holds one runs its iterations without recursing, and a `do` that
holds one runs its body and its catch as functions every step inside it enters again, so the drop of
a suspended future (`Panic.droppedFuture`) unwinds through the scopes it stopped in, their `catch`
handing on a destructor's panic (`Panics.unwound`). A temporary with glue uses the same optional
holder as it does in a synchronous body; that holder and its live flag are lifted when the temporary
survives a suspension. A local one method binds and another reads is an optional field every read
unwraps, or a `Place` where a closure names it, so both reach one place (`resume/lifted.rs`). Its
every read is renamed to the field, which is exact only where one binding has that name, so a saved
name bound twice is an internal error.

An async block reaches no variable of the function it is written in, as its methods are its class's.
It is made with each local it borrows: a constant as its value, and a variable as a `MutRef` of it,
through which the block reads and writes the function's own (`body/suspend/borrowed.rs`). Nor is the
class in the extension of the protocol a trait's default is in: it is generic at the witness the
default runs in, `SelfWitness`, which names there what `Self` and the protocol's own names do in the
extension (`body/scope.rs`). The holder a function's address is read from is generic the same way.

## Futures

A future of the crate's is polled in place through its `FutureWitness` (`calls/futures.rs`); the
call argument's type determines every reborrow layer in the receiver's place, and a direct runtime
poll reads through a `MutRef` only when the mutable-reference representation made one. In
particular, `Pin::as_mut` of a pinned box names the box's value with such a reference even when that
value is a runtime future object.

A `dyn Future` is the runtime's future of what it gives, a box of the crate's future coerced to one
boxed again around the runtime's `Future.polling` of it; a mutable reference unsized to `dyn Future`
is a non-owning runtime future that polls the value in its original place, and an `Rc` of one keeps
its allocation and counts, its object the runtime's `Future.placing`, which polls the value in its
place there and drops it with the allocation, and an `Rc` of a `RefCell` of one the cell's borrows
too (`body/coercions.rs`, `items/objects/within/`). A `Weak<dyn Future>` and `Weak<dyn Fn>` preserve the same weak allocation
while adapting the upgraded value to the trait object.
