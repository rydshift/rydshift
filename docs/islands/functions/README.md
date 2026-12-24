# An island function is exactly the function

What is an island function, and what crosses to one and back.

- `reaching.md`: which set-aside items are island functions, how callers and dependencies reach
  them, and generic functions at proxies.
- `values.md`: the export, values that cross as themselves or as bytes, and the codecs of structs
  and enums, the crate's own and linked crates'.
- `collections.md`: collections as they are laid out, `Rc`, `Arc` and `Weak`, trait objects in a
  shared allocation, and allocations and cells lent from one crate's island to another's.
- `cells.md`: cells, mutable references in them, atomics, once cells and locks, and values the
  island keeps in boxes inside what the program shares.
- `borrowing.md`: what a parameter borrows and its holder, text and runs placed where the program
  has them, slots and what they share, mutable references, and what is given back.
- `handles.md`: types whose values the island keeps and the program holds by handles, their drop
  and copy exports, handles inside containers and records, and what a handle keeps borrowed.
- `selection.md`: what is refused, what only set-aside code reaches, statics and evaluated
  constants, and what pointer width and layouts the island holds to.
- `placement.md`: where an export is written into the crate's source.
- `addresses.md`: where what the island lends lies, in a program that reads addresses.
- `adapters.md`: function pointers, `const fn`s, bodies a macro writes, and records that cross by
  an adapter.
