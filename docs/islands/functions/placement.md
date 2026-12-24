# Where an export is written

What is written into the crate never moves a line of it, nor anything along one: an export goes
at the end of a file, on the line of a module's closing brace, or, where code follows that brace
on its line, at the end of another line of the module where only a comment follows
(`Position::After`, `home/place.rs`). What names a function, a method or a type a function's
body declares is written among the items of the block that declares it, where nothing but a
comment follows a statement on its line, inside an anonymous constant: the block's items see each
other, as a module inside the block would not (`Position::Block`, `home/block.rs`). A function of
a module a macro writes is exported from the
nearest module around it with source of its own, when that module can name it. A file that is the
source of several modules declares its exports in each with no export name; each module out to
the nearest whose source is its own hands them on, and that one names them (`Relay`,
`shim/relays.rs`), so each copy's function is reached through its own module. A method of an impl
inside another item, as the `const _` a derive wraps its impl in, is exported from the module
around that item, named through its type and trait as rustc prints them. A `#[track_caller]`
function is called by its export alone on a line the export marks, and a panic located there is
raised in the program at its own call of the function (`Located::Caller`). What is written names no type: an export's held values and
a codec's fields are whatever the function and the type declare, so a private type in a
private module crosses like any other.
