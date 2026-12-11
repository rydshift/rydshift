# Islands of Swift programs

The back end's islands are native (`island/`): rustc compiles the crate for the machine the program
is built on, a Mac or a Linux machine on x86_64 or aarch64 (`island/native.rs`), as a static
library, a library's `<crate>.island.a` beside its root file and a binary's `bin/<name>.island.a`,
which holds its library's and its dependencies' island functions too; generated code calls each
export through the C ABI. Each crate whose code calls into an island has a C module,
`RydshiftIsland_<module>`, in `<crate>.island/` beside its root file (`island/header.rs`: a module
map that links the libraries of the system rustc links a static library with, and a header that
binds each export's C name to its symbol, which Mach-O spells with an underscore and ELF without),
which the file imports.

A value that is one value of the machine crosses as its C type, and a slice of them or a `&str`,
where every value of the function crosses as itself, as where its elements start and how many there
are: the island borrows them where the program holds them, and changes a `&mut [T]`'s in place
(`island/binding/slices.rs`, the runtime's `Island.lendSlice` and its kin). Anything more crosses
through the byte codec (`island/binding.rs`, `island/wire.rs`, the codec of each struct and enum
that crosses its `_islandCodec()`). An ordered collection's codec is handed its keys' `Ord`, and a
hash map's or set's of `RandomState` their `Hash` and `PartialEq` and the group its table reads,
each from the key's type alone (`witnesses/keys.rs`, `IslandOrdered.swift`, `IslandHashed.swift`).
A type whose values stay in the island is a struct of its
`IslandHandle`, whose glue releases it through its drop export. A built island is checked by its
archive's symbol table, a BSD one on a Mac and a GNU one on Linux (`island/archive.rs`,
`island/check.rs`), and the conformance check links the archive of each program it compiles
(`conformance/islands.rs`).
