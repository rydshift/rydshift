# Islands

`island/` is not a family of `std`: it hosts an island. `Island.load` reads the island from the
address of its file, `Island.instantiate` gives it a WASI host (`wasi.ts`) in place of an operating
system and `Island.call` calls one of its exports, throwing a panic that unwound inside it as the
`RustPanic` it is. An island's memory is addressed by 64 bits, so every place and size it hands the
host or takes from it is a bigint, read as a number while it is safe (`memory.ts`), and a size the
host writes back is 8 bytes.

A value that is one value of the machine crosses as itself through the codec of its type
(`codec.ts`: `Island.u32.lower`, `Island.u32.lift`); a `usize` or an `isize` crosses as the 64-bit
integer it is, held as the program holds pointer-sized integers (`Island.usize`, or `u64` and
`u64Number` under the other holdings). Anything more crosses as bytes (`wire.ts`): the arguments are
written into what `Island.begin` gives, `Island.send` calls the export and gives its answer to read,
and each value is written and read by the `encode` and `decode` of its codec (`Island.text`,
`Island.vec(Island.u8)`, `Island.option(...)`); a tuple, a struct or an enum has its codec written
out by the back end, over the codecs of its parts. A struct's or an enum's is declared once by the
module, made the first time it is used (`Island.lazy`, `islandCodec0`), and every place a value of
it crosses names it; one inside a record that holds itself refers to that record's codec
(`Island.recursive`, `makers.ts`) and is written where it is. A slice codec encodes either an array or
a mutable slice view and decodes an owned array; `Option` and `Result` preserve that distinction for
nested slices. Only the `write*` functions of `wire.ts` touch a writer's buffer, since making room
may replace it.

What the host provides is listed twice, here and as `WasiFunction` in the back end's
`runtime/island.rs`, which is what a built island's imports are checked against (`island/check.rs`):
add to both. The host writes what the island writes through the io module, behind whatever of a line
the program has waiting, so the two keep their order. A host import never throws, since Rust code is
on the stack: it answers with a WASI error number. `proc_exit` is the one that cannot return, so
`std::process::exit` inside an island is exact where there is a process to end and not in a browser,
where it unwinds through the island.

An island compiled for threads imports its memory: `Island.load` makes it shared and addressed by 64
bits, as large as the import section asks (`memory.ts`), and refuses one addressed by 32, and every
thread is a worker of the runtime's (`thread.ts`) over the same module and memory, started by the
spawner (`spawner.ts`), a worker that never waits, which each thread asks through a port
(`threads.ts`). Only the program's side starts the spawner (`spawning.ts`), so no worker module
imports one that starts it: a bundler refuses workers that start each other. Every read of a shared
memory asks for a view as large as it reads (`memory.ts`'s `buffer`), since another thread may have
grown it. The design, and where a thread may wait, is `docs/multithreading.md`.
