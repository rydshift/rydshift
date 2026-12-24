# What a parameter borrows, and what is given back

A parameter may borrow, at any depth: a reference, text, a slice,
`&OsStr`, `&Path`, and any of them inside an option, a tuple, an array, a collection, a box, a
`Cow` or a struct or an enum generic over lifetimes, a linked crate's where this crate can build
it. The host writes what a reference refers to where it meets the reference. The export reads the
value with one holder per parameter (`wire/lend.rs`, `Held`): what each reference refers to is read
into a box the holder has, and the value is made around references to those (`Lent`, whose impl for a
record is written field by field, `lent_codec`). The holder lets go of each box after the call with
no destructor of the program's run. What a value owns beside what it borrows, a `(String, &str)`, is
the function's, which drops it. The holder lives for the call, or as long as what the call gives that
may borrow it (`HeldFor`). What borrows for `'static` has a holder that is never dropped, save text: a
`&'static str` read by the island, a parameter or a field among any value's, is kept for the rest of
the run once for each text it holds, and every later read of the same text borrows the one kept, as is
a `&'static [&'static str]` once for each list of texts (`wire/interned.rs`). Text crosses after a
byte that says whether it is in an allocation the island keeps a copy of, and which and where
(`wire/allocations.rs`), and a slice, a vector or a boxed slice says the same after a bit of its
length (`wire/lend/runs.rs`, `wire/lend/rows.rs`). Both are placed so only for a function
whose code, or the crate's code it calls, reads the address of text, of a run or of an element of
one: makes a raw pointer of it, writes one with `{:p}`, calls a function that gives a raw pointer
of text it is lent, or lends text or a run to another crate's code that turns a pointer into an
address, as `nom::Offset` subtracts two pieces' (`IslandExport::lent_text`). That code is read of
its MIR at the types it is called at, through what it calls outside the standard library; a call
no body is known for counts as one (`classify/scan/related.rs`). A pointer the function only reads
through, offsets, casts to another or tests for null says nothing of where the text lies
(`classify/scan/observed.rs`). A
function that may give back some of what it is lent, or hand it to what it calls of the program's (a
closure, a trait object or a method of the crate's traits handed a reference to a run,
`classify/scan/handed.rs`), is lent it so too, where the program keeps the place of it already
(`LentText::GivenBack`). The Swift runtime lends each with the array storage it is
in, and the island keeps one copy of each allocation, written again where its bytes changed: what is
lent again, or lent to change, is where it was, a `&str`, a `&'static str` and the borrowed half of a
`Cow` alike, so addresses the island reads of what the program lends compare and subtract as Rust's
do. The elements of a run that own memory or borrow are in slots, one to each the allocation has: a
lend that overlaps another borrows the element that is there, and the last to end takes it out. What
an element borrows of what its holder read, as the text of a `&str` in no allocation, moves into
the slot with it, so lends from other threads at once and past their calls share it as Rust's do
(`adopting.rs`); cells' boxes stay the holder's, whose loans keep them, and each lend of what is
lent to change, as of a `&[&mut T]`, or of a place a moved cell refers to, gives it back or sends
it home from a copy (`pools.rs`), which keeps the boxes the copies refer to, cells' among them,
until the last copy is given back or sent home. A place a cell the element read refers to goes
home with that cell's holder. Bytes borrowed past the call that lent them, as a
`&'static str`, never change: where the program's differ there, its allocation is gone and another
took its place, which gets a copy of its own. Text or a slice the island gives back from a copy says
where it is, and is the program's own there: in Swift the part of what the call or a call it is
inside lent (`IslandLentText.swift`), in TypeScript a `Ref` into the lent text (`text-wire.ts`) or an
array laid where the lent one's elements lie (`runs.ts`, `layGivenBack`). A TypeScript array is an
allocation, which a mutable view of it is in too; the runtime names each one that is collected
before the next placement it writes, and the island lets go of its copy (`releases.ts`). TypeScript
text has an allocation only in a crate that reads the addresses of text, which holds strings as
objects, and a crate that lends text to a function that reads addresses is one
(`Island::places_lent_text`, `capacity.rs`): a placed `Ref` crosses with its allocation and offset. A
struct or an enum of a crate borrows only where a
field does: one that names a lifetime only in a `PhantomData`, as an island value of a family
generic over a lifetime does, holds nothing borrowed and crosses as bytes, as the marker crosses
as nothing (`holds_borrow`). Nor does a value the island keeps, of a type that names no lifetime,
as clap's `ErrorInner` is beside its boxed `dyn Error` source: it borrows only what lives for the
run, and crosses by its handle. One changed in place, by a `&mut`, keeps
what it borrows where it is only in the island, as a copy read for each call would move it, and an
iterator that measures what it yields by its addresses, as unicode-segmentation's
`GraphemeIndices` does, would answer wrong: its values stay in the island where they can, held by
handles, and keep what they borrow of what was lent. A copy behind a shared reference is let go of after the
call as the holder's boxes are. Given back, a value that borrows is written field by field, each as
what it borrows, for `'static` among it (`Ways`), and so is one that is not generic but holds such a
field at any depth. One a cell holds is read and written whole in the cell, each reference in it as
a cell holds one, also where the same type is lent directly beside it (`Celled`). A `Cow` is which it is, then what it borrows or what `ToOwned` makes of it. A mutable
reference may be a parameter or inside one. What it refers to is written back when the call ends, also
when it ends in a panic, parameter by parameter and in each the last read first, since what borrows
was read after what it borrows (`Held::give_back`). The host reads each into the place that was lent
before the panic goes on (`Island.sendChanging`, `island/changing.ts`, `IslandChanging.swift`). What is
lent to change for `'static` does not cross (`Why::Static`): the function may keep it past the call,
and the program would not see what it changes then.

What is given back
may borrow at any depth. A mutable reference given back, by itself or inside an option, a result,
a tuple or a collection of the standard library's, refers into what the function was lent to
change, where the function is lent any: the export finds where it refers among the places it
holds for each parameter, by walking them as their cells are walked, and writes that as the
parameter, the place and the path of parts down to it, or the run of elements or bytes of a slice
or text (`wire/located.rs`). The program finds the same place in its own value once what the
island left there is read back, each codec saying where the part at a position of its value is
(`island/placed.ts`, `island/parts.ts`, `IslandLentPlaces.swift`), and changes its value through
it from then on. A box and a `Wrapping` are the value they hold there, and no part of their own. A
mutable reference inside a struct or an enum given back is refused, as is one where nothing is lent
to change.
