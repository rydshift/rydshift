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

What the host provides is listed twice, here and in the back end's `runtime/island_imports.rs`
(`WasiFunction`, `ErrorFunction`, `ThreadImport`), which is what a built island's imports are checked
against (`island/check.rs`): add to both. The host writes what the island writes through the io
module, behind whatever of a line the program has waiting, so the two keep their order. A host import
never throws, since Rust code is on the stack: one of the system interface answers with a WASI error
number, and one of the module `rydshift` with what says it failed, keeping what was thrown for the
island's caller, which throws it once the island has returned (`host-errors.ts`).

The module `rydshift` reaches the program's errors and the host's errors of the operating system. The
island holds an error of the program's, the payload of an `io::Error` it was handed or lent, by a
handle into a table of its instance (`HostErrors`), and formats it, asks for its source and lets go of
it through `error_format`, `error_text`, `error_source` and `error_release`, which says whether the
island owned it: a lent one stays the program's. The program holds an error the island keeps by its
address (`errors.ts`): one it owns drops through the island's `error_release` export, and the slot of
a reference to one the island gave back is let go of once a `FinalizationRegistry` finds nothing holds
it. A payload of a type of the island's crate crosses as its value (`docs/islands.md`): the program
finds the type by rustc's identity in the layout of the object copy a worker's message registers
(`registered.ts`, `errorCopy`), answers the island's `payload_known` by it, and writes and reads the
value by that copy's codec. A thread the island spawned has no program to reach, so one that reaches
an error of the program's aborts. The island's standard library numbers an error of the operating system as the host does:
`os_code` gives the host's number of WASI's, by the platform's table (`wasi-errnos.ts`, written by
`pixi run generate:wasi-errnos` from the `libc` crate the toolchain vendors), and `os_kind` and
`os_text` give the host's kind and text of one, by the table of `io/os-errors.ts`, as the program's
own do (`docs/islands.md`). `proc_exit` is the one that cannot return, so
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
