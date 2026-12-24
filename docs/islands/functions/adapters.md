# What crosses by an adapter

A function pointer crosses as a value of a function trait, by the number the program knows it by
and the address the island does (`proxies/adapters/functions.rs`). The island calls each of the
program's functions through a trampoline of its own, a function of the pointer's signature that
calls the program's function it holds: the island makes as many of a signature as the program
makes functions of it into pointers, which every crate's analysis counts where its code reifies a
function or a closure, at each instance of generic code that does (`classify/trampolines.rs`).
Each manifest keeps its crate's counts, and the island's build writes the trampolines of their
sum into the code that holds them (`shim/trampolines.rs`).

A `const fn` that crosses by an adapter is one const code may call too, which no island runs. It
selects between two functions written beside it, as the standard library's own selecting
functions do (`const_eval_select`): the body it has in the crate, which rustc evaluates for a
constant, and the call of its island function, which the program makes
(`proxies/adapters/constant.rs`). The translated function calls the second. A method of a trait's
impl has nowhere beside it to write them, and one that gives an `impl Trait` would give two
types: the body of either stays as the crate has it, which const code and the island run, and
the translated function calls a function of its module in its place, as for a body a macro
writes.

Where a macro writes the body of a function that crosses by an adapter, nothing can be written in
the body's place: the adapter writes a function of the module beside its island function, which
calls it, and the translated function calls that one with its parameters as they are handed
(`proxies/adapters/runtime.rs`). The body stays as the crate has it, which const code and the
island run, and what it needs is the island function's. An `async fn`'s body is its future, which
the program has to make itself, so one a macro writes is refused.

A struct or an enum of a crate's own that holds what crosses by an adapter, a function pointer, a
trait object or a future, crosses by the adapter as its fields (`convert/records.rs`): a struct's
as a tuple of them, an enum's as a `Result` of its first variant's fields or of the rest, each
converted as it crosses. The side that has the value reads its fields out without dropping it,
and the other makes the value again, so its destructor runs once, where the value ends. Where
the function's module cannot reach a field, the record is taken apart and made by two functions
over its generics and bounds, written in a module of island values inside the deepest module a
field is private to (`Reached::Helped`). One of another crate's whose fields are private or that
it may add to is refused (`CannotCross::RecordUnreached`); one that holds itself has no
conversion of a finite size.
