# What is refused, and what the island holds alone

Anything that does not cross is
an error that names the item and the reason (`CannotCross`), unless nothing translated
can reach the item: a private function, method of a type's own impl, constant or static
that only set-aside items name is compiled into the island with them and needs no export
(`Reach`), and so is any item, set aside or not, that only set-aside items name: code only
an island uses is never translated. A static that holds state (`mut`, thread-local, the key of a
`thread_local!`, or not `Freeze`) is one value of the program: once island code reaches one, the
island holds it, and every item that names it is set aside with it (`select/shared.rs`); one of
those that translated code reaches and that cannot be an island function is an error, since the
static would be held twice. A constant or a static generic at nothing whose initializer has a
need is no island code at all: rustc evaluates the initializer as the crate is compiled, so the
item is translated as the value rustc gives (`resolve/evaluated.rs`), read off its interpreter
part by part: scalars, text, slices, references to other statics, tuples, arrays, the crate's
structs and enums without a destructor, the standard library's variants, and functions of the crate
made pointers. A value of other parts, a union's bytes among them, leaves the need where it was. A
method of a trait's impl that names a static that holds state is no function translated
code calls, so the type it is an impl for is set aside with it: its values stay in the island,
where the method runs, and translated code holds them by handles. The same is true of a struct
or enum of the crate that a function set aside takes or gives and that keeps it from being an
island function, a value that borrows or holds what does not cross as bytes: a handle holds any
value. So is one translated code builds values of itself that a set-aside function takes or gives
by handle: kept in the island, its constructors run there too. Selection gives each such type as a seed (`Selection::seeds`), and the
crate is classified again with it seeded, since what crosses is decided by the types whose
values stay in the island, until a selection seeds nothing. A thread drops its
`thread_local!` values in one list, the last made first, so once the island holds one whose value
has a destructor it holds every such key of the crate, and what names them runs there too. A
set-aside item is never silently absent otherwise. An island's pointers are as wide as those the
crate was analysed with, so `usize` and `isize` cross as the 64-bit values they are, and what the
island computes of a pointer's width, a zero-sized vector's capacity among it, is what the
program would; a back end whose island's pointers are narrower refuses an island function that
takes or gives one. A layout query whose answer in the island
is not the answer of the analysis stops the island's build at the query: both sessions
gather what each query learns (`resolve/classify/layout.rs`) and the island's compares.
