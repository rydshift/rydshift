# Where what the island lends lies

In a program that reads addresses, the island writes where each shared reference it lends a closure or
a method of the program's lies before the value (`Handed::Placed`, `wire/lent_where.rs`), and the
program holds the reference at that address (`IslandLentWhere.swift`, `island/lent-where.ts`): of a
value, of a part of one and of a slice's elements. Text and runs the island lends from its copy of
what the call lent are the program's own, which keep their place. Text and runs of the island's own,
the reference lent or any inside the value (`&(&str, u8)`, `&[&str]`, a `&String`'s buffer,
`&(&[u32], u8)`), or inside a value that holds text or a run it moves or copies to the program
(`Handed::Addressed`, `Resolver::moves_placed`), say where they lie after the byte before them
(`ISLANDS`, `wire/allocations.rs`; a run adds the size and alignment of an element), and lie there
in the program for as long as it holds them: TypeScript's at a fixed place (`text-wire.ts`,
`runs.ts`), Swift's in tables that keep the storage of their bytes or elements weakly by where it
lies in Swift, a piece or a window as far into it (`IslandLentWhereText.swift`,
`IslandLentWhereRuns.swift`, read by a `MutSlice` made of no place of the program's). The buffer
of a vector, a string, a boxed slice or a boxed `str` the island moves or lends says so too
(`give_buffer` in `wire/parts.rs`, the vector's `Encode`), and the program keeps it there while it
holds the buffer: a vector's elements until they outgrow its capacity, as Rust's move when it grows
(`ElementLying` and `Vec.lies(atIsland:)` in `IslandGivenBuffers.swift`, `elementsAt` in
`lang/address.ts`), a string's bytes in storage with room for its capacity, and a box at the
address of what it holds (`Box.dangling`). A function pointer is refused there, as an island calls
it with copies. A shared reference to a sized value the program reads the addresses of, nested in
what crosses (a `&Point` in a `&Pair` or a `&[&Point]`, or given back in an `Option`), crosses as
the value it refers to: TypeScript's `addressed` wire, Swift's `IslandCodecs.heldValue`
(`IslandLentWindows.swift`). The program's own references keep their places. An export lent a value
that may give back a shared reference to a sized value (`LentValues::Placed`) notes where in its
arguments it read each value and run it was lent, and after its answer writes where each such
reference in it refers (`wire/lent_values.rs`): where in the answer its value is, then what was lent,
by where it was read and the path of parts down to it (`Walker::locating`); an allocation both sides
share, by its link and a path; or the island's own memory, by its address. How many bytes those take
is the answer's last `u32`. Every shared reference to a sized value takes its own in the order they
are read, whether or not the program reads its address (`passed`), as one's value may start where
another's does.

The program's writer notes what it lends (`givingLentValues`). A reference to a whole value it lent
is its own. One to a part of it is found by the parts of the codecs it was written with, and lies at
the value's place and the offset of each part on the way in the program's own layout, which the
driver hands the export (`IslandExport::lent_layouts`, `crossing/lent_layouts.rs`): the island's, of
another target, differs. What a box holds has the box's own path, so it is found by its type, and an
element, a key or a value of a collection lies where the collection lends it. One to the island's
memory lies at the island's address, an object in TypeScript by `placePart` and in Swift by
`PlacedObjects` (`given-references.ts`, `lent-parts.ts`, `lent-collections.ts`; `IslandLentValues.swift`,
`IslandLentParts.swift`). A function of a module or of a type's
own impl that an island reaches through one export takes and gives such a reference at the top of
its signature as the program's `MutRef` in Swift too (`places_island_references`).
