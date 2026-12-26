# Values the island keeps, held by handles

A struct, an enum or a union with a need of its own, declared in
a module, keeps its values in the island. One generic over no type or constant (a lifetime is no
matter), or over types only, each with a default, that no field holds a value of and no destructor
of its own reads, as clap's `Error<F>` names its formatter by a marker alone, lays out and drops
its values alike whatever it is generic over (`instances_alike`), so its exports name it at its
defaults, and a copy of one inside what is lent is read at any of them. A value of any other
records, as the island gives it, how its instance drops and copies it (`handle::give_instanced`),
in the wire of the crate that declares the type (`InstanceRecord`), and the type's one drop
export and one copy export go through that record. Where such a type is `Copy` at some instance it
has a copy export, and the program frees each of its values when nothing reaches it, so a value
of an instance with drop glue that is not `Copy` would be dropped late: it does not cross
(`Why::DroppedUncopied`).
The generated code holds each by a handle (`Representation::Opaque`,
`Island.handle`), and the island drops it through a drop export when the generated code lets go
of it (`Island.release`), running its destructor there. A value of a `Copy` type is copied in the
island, through a copy export, into a box of its own, so a change through one copy never reaches
another; one lent by value is read where the program keeps holding it (`Access::Copied`). Such a
type has no destructor, so the program frees each copy when nothing reaches it: TypeScript
through a `FinalizationRegistry` (`Island.copiedHandle`, `Island.copyHandle`), Swift in the
`deinit` of what holds the handle (`IslandKept`, `Island.copy`). Swift may let go of that
holder as soon as its handle is read, so a copy and a call that hands such a value hold the
holder until the island has read it (`Island.kept`). A slice of such values that an
island function is lent or gives back is where the island keeps them, and crosses as where its
elements are and how many (`Lend::Elements`, `Given::ShownElements`, `Island.handleElements`):
a row translated code holds is its own and is no such slice, so what calls the function is set
aside to call it in the island with the row it holds (`row_callers`), while code that keeps such
values in a row, moves them and lends each alone stays translated. This remains true when
translated code in another crate holds the value: the declaring dependency's manifest hosts the
drop and copy exports, and the program's one island includes that manifest. A dependency's public struct
or enum that holds such a value in its fields, at any depth, keeps its values in the island too
(`holding_types`), so a crate that links it lends one to its island where the island reaches
what it holds. A value of such a type that an item which cannot be an island function itself
builds of fields alone, each crossing whole, is built in the island by a constructor of its
variant: an island function that takes the fields in the order they are written, which is the
order Rust evaluates them in, and gives the value's handle (`classify/built.rs`,
`Classification::constructors`). The item stays translated and calls it, so generic code builds
such a value without running in the island. Within the declaring crate, whatever reads or builds its fields or tells
its variants apart is set aside with it (`representations`), and so is such code of a crate that
links it, which reaches only the fields Rust lets it: the program's one island compiles each
crate's set-aside code beside the crates it links, and a handle is an address any of them reads.
A type that holds a raw pointer stays in the island once set-aside code reaches its
representation, since what the pointer points at is in the island's memory (`keep_pointing`). A
reference to a struct or enum of the crate whose address the crate's code may read, by making a
raw pointer of one or writing one by `{:p}` (`Scanned::addressed`), crosses by no copy, since a
copy is at another address than the value Rust refers to: the type keeps its values in the island,
and a pointer to one is the island's address of it (`Why::Addressed`).
What reaches them and cannot be set aside or be an island function, such as a generic function
taken as a value, is refused there, and code of a module that reaches them where it is resolved
(`reject_linked_fields`). A value the island keeps that is found inside a value lent behind a shared reference, as syn's
`Expr` is in a `&Punctuated<Expr, Comma>` or a `Cell` in an `Option<&Cell>`, is written as its
handle, and the island reads a copy of the value where it keeps it and lets go of the copy
without its destructor once the call is over (`RecordCodec::Kept`, `handle::read`): the copy
is never given back, kept for a handle, nor dropped. One that may change through a shared
reference, which is not `Freeze`, changes where it is lent and goes home changed. One that is
`Sync` besides, or of another crate, is refused there: another thread may reach it at home
meanwhile (`Why::Interior`). A
handle crosses as `T`, `&T` or `&mut T`, or a shared reference to a `&T` through any number of
them, which the export lends as a borrow of its own (`Lend::HandleReferenced`), borrowed for as
long as the program likes, `'static` among it, since what it reaches is kept by the island until the program lets go of it,
and comes back as `T` or `&T`. It crosses by value inside a container of the standard library too:
an `Option`, a `Result`, a `ControlFlow`, a tuple, a `Vec`, a `Box`, a boxed slice, an array, a
`Range` or the values of a `BTreeMap` or a `HashMap`, any of them inside another. Such a value is
described by its parts (`classification/shape.rs`, `crossing/parts.rs`), which one walk reads for
both ways. Given back, each value the island keeps is moved into a box of its own as the rest is
written (`Given`, `wire/parts.rs`), and one already in a box is handed over in it
(`handle::give_boxed`). Handed to a function, each is moved out of where it is kept as the rest is
read (`Lend::Taken`, `shim/taking.rs`), and the function drops it; one of a `Copy` type is copied
out, since the program still holds its own. Lent to change, the container is read the same way and
what the function leaves of it is written back as new handles, also when it panics
(`Lend::ChangedParts`). A struct or an enum a handle cannot hold, one generic over types or a
linked crate's, holds such values too, at any depth: each is written as its handle by the codec
written beside its type (`RecordCodec::Kept`), so the codec of what holds it moves it into a box of
its own as it is given back (`GivenPart::Held`), and out of where it is kept as it is taken or lent
to change (`TakenPart::Held`). The same codec reads a copy of one lent, so the bytes being read say
how the host hands over what is in them (`Handing`). What a reference given back refers to is
copied to the program with the address of each such value where the island holds it, or where the
program does if it lent the value for the call (`HeldFor::Answer`, `Walker::named`). A value whose size only a pointer to it knows, which ends in a slice, in
text or in a trait object, as winnow's `BStr` does, is held by its address and that pointer's
metadata, the length or the vtable as one of the island's words (`Pointer::Wide`,
`handle::Placed`, `Island.wideHandle`, `IslandWideHandle`); its drop export takes both. The
island reads the metadata with the `ptr_metadata` feature, which every island session turns on;
a sized value's pointer has none, and its handle is its address alone. A handle that comes back
generic over a lifetime, or a reference to one, may borrow what the island keeps, and what the
program lends it shared as bytes, which a value made of them by a cast of its pointer points into, which the export then keeps for as long as the handle lives (`HeldFor::Values`,
`wire/kept.rs`): every export enters a frame, what is kept is shared by the frame and each value
the call gives, a value given back or lent hands what it keeps to the call it goes to, and the
last of them to be dropped frees it, on whichever thread drops it: an `Arc` may be let go of on
another, so what it borrows has to be `Send`. A shown value or slice keeps it until another is
shown where it is. A value lent to change, or that may change through a shared reference, may store what
another parameter borrows for as long as the value's own lifetime, or for longer: it keeps what the
call keeps from the end of the call (`Lend::Storing`, `kept::storing`, `crossing/kept_lent.rs`). A method of an island value of a family generic over lifetimes is an export whose frame
keeps what it keeps in the frame of the call that bound the family's types, whose lifetimes those
are (`island_values::within`, `Frame::kept_in`): an item the program's iterator lends for one, as
`Extend<&'a str>` takes, lives as long as the vector the island extends with it. What the export
is lent to change is kept so too, as the future of an `async fn` that takes a `&mut [u8]` keeps
it: the program writes a number before it, as it does a cell's, and what it holds goes home among
the news of the cells under that number once the last value that keeps it is dropped, which is
when Rust's borrow of it ends, in place of when the call does (`IslandExport::goes_home`,
`kept::keep_going_home`, `Island.goesHome`, and `Island.homeNamed` and `Island.changesGoHome`
where the argument holds the `&mut`s it lends inside another type). What holds an `io::Error` cannot be kept so, and such
a handle is refused where its lifetime is one of those (`BorrowsLent`). A `&mut Formatter`
crosses as its options (`wire/format.rs`, `Island.formatter`): the island formats with a
formatter made from them, which the standard library offers only with the
`formatting_options` feature, so every island session turns it on with `-Zcrate-attr`, and
what it wrote is written back after the call, however the call ends (`Island.formatted`). The impls of traits for
such a type that nothing translated has a value of, and every such type's destructor, are
the island's alone (`select/kept.rs`).
