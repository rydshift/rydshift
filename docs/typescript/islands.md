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
may replace it. Each collection's codec takes it
apart and makes it again as it is laid out (`island/collections.ts`, `docs/islands/functions.md`), so no
comparison or hash of the program's runs. A mutable reference inside another value has a codec that
records its place on the call's writer, and `Island.changed` reads back what each parameter recorded
(`island/changing.ts`).

What the host provides is listed twice, here and in the back end's `runtime/island_imports.rs`
(`WasiFunction`, `ErrorFunction`, `ThreadImport`), which is what a built island's imports are checked
against (`island/check.rs`): add to both. Its random bytes are the platform's
(`crypto.getRandomValues`), made apart and copied in, as the generator fills no shared memory and a
limited amount at a time. A standard stream is read or written and no more, and of no kind of file
WASI names (`fd_fdstat_get`), so `IsTerminal` finds no terminal: its bytes are the program's
streams', which no terminal of the island's own holds. Standard input is read through the program's
buffer of it (`readStdinBytes`), a byte at a time, so the two read one stream as Rust's code does
through one buffer: the island's own `BufReader` holds no byte its code has not read. No directory
is open for the island, so `std::fs` finds none to resolve a path in, and a call that names a
standard stream as a directory is told it is not one. The host writes what the island writes
through the io module, behind whatever of a line the program has waiting, so the two keep their order. A host import
never throws, since Rust code is on the stack: one of the system interface answers with a WASI error
number, and one of the module `rydshift` with what says it failed, keeping what was thrown for the
island's caller, which throws it once the island has returned (`host-errors.ts`).

A generic island function holds the program's values through `proxies.ts`: generated code makes
the call's proxies with the program's implementation of each method they forward
(`Island.proxies`), a holder of each slot's values (a type parameter, or an associated type its
bounds leave free) with how it makes, reads and replaces what is behind a mutable reference to
one, and drops and copies one (`Island.proxySlot`, `proxy-slots.ts`), and hands each value by its
entry (`Island.proxyOwned`, `proxyShared`, `proxyMutable`), the entry of each slot's
implementations first (`Island.proxyTypes`). The island calls a method and lets go of a value
through the module `rydshift`'s `proxy_call`, `proxy_answer` and `proxy_release`, tells which
value it put in a place it was lent through `proxy_put`, copies one through `proxy_copy`, reads what a
method left of what it lent it to change through `proxy_left` (`Island.proxyLeft`), and moves a
value into another call's slot, points a slot at another call's, and keeps a slot's
implementations past its call through `proxy_rehome`, `proxy_alias` and `proxy_retain`
(`docs/whitepaper/generic-islands.md`); what the
program throws there is kept by a number the island unwinds with, and `Island.call` throws it
once the island's outcome says the program panicked. A thread the island spawned that reaches
one of the program's values aborts, as one that reaches an error of the program's does. A
function whose bound fixes one of its type parameters is written at the fixed type, under an
overload of its own generics that its callers see (`items/overloads.rs`).

The module `rydshift` reaches the program's errors and the host's errors of the operating system. The
island holds an error of the program's, the payload of an `io::Error` it was handed or lent, by a
handle into a table of its instance (`HostErrors`), and formats it, asks for its source and lets go of
it through `error_format`, `error_text`, `error_source` and `error_release`, which says whether the
island owned it: a lent one stays the program's. The program holds an error the island keeps by its
address (`errors.ts`): one it owns drops through the island's `error_release` export, and the slot of
a reference to one the island gave back is let go of once a `FinalizationRegistry` finds nothing holds
it. A payload of a type of the island's crate crosses as its value (`docs/islands/errors.md`): the module
that declares the type registers, by rustc's identity of the type, the island's codec of its value,
which may hold what stays in the island, and what makes its error vtable (`registerPayload`), and
each module that calls the island imports that module, so the registration runs before any call;
the program answers the island's `payload_known` by that identity, and writes the value of an
object whose layout names it, and reads one, by that codec (`registered.ts`, `payloadCopy`,
`errorCopy`). A message copies such an object as any, where one can. A thread the island spawned has no program to reach, so one that reaches
an error of the program's aborts. The island's standard library numbers an error of the operating system as the host does:
`os_code` gives the host's number of WASI's, by the platform's table (`wasi-errnos.ts`, written by
`pixi run generate:wasi-errnos` from the `libc` crate the toolchain vendors), `os_errno` WASI's of
the host's, and `os_kind` and
`os_text` give the host's kind and text of one, by the table of `io/os-errors.ts`, as the program's
own do (`docs/islands/errors.md`). `proc_exit` is the one that cannot return, so
`std::process::exit` inside an island is exact where there is a process to end and not in a browser,
where it unwinds through the island.

The host gives an island every call of WASI's first version, and the module `rydshift_sockets`,
which the island's C library makes sockets and socket pairs, resolves names and makes pipes
through (`docs/islands/system.md`). The standard streams are each thread's host's own; every other descriptor is
held by one worker of the island's, started as the island is made where it makes any and the
program runs in a process (`system/`). The worker never waits: a thread sends it a call with a
shared channel and waits on the channel, and the worker answers into it at once or once the event
the call needs has come. The program's thread sends to it directly, and each thread of the island
through a broadcast channel named in what the threads share. The worker holds files and
directories by the host's descriptors, every path under the root, which is the island's one
preopened directory, and each file's offset, since Node has no `lseek`; sockets through Node's
`net` and `dgram`, what arrives held until the island reads it, a Unix stream socket through a
path of `net`'s, whose file is linked aside while Node closes its listener and put back, since
Node removes it and Linux does not; names through `dns.lookup`, each failure the `EAI_` code of
the island's C library with the host's own text of it; and pipes and socket pairs, which Node
makes none of, in its own memory. `poll_oneoff` on any of them waits in the worker
until one is ready or the earliest clock is due. The island's C library reads and changes the
process's working directory, changes a file's mode and owner, and finds the account's home,
through `current_directory`, `change_directory`, `change_mode`, `change_owner` and
`home_directory` of the module `rydshift`, and its standard library finds the program's file
through `current_program`. WASI's calls carry no mode a file is created with, and its `filestat`
no mode, owner or blocks: `creation_mode` gives the host the mode the next `open` or `mkdir` of the
calling thread creates with, and forgets it after; the host writes a status's whole mode in the
four bytes after the file's kind, which its layout leaves unused, and keeps the rest of it for the
thread, which `stat_rest` reads into `st_uid`, `st_gid`, `st_rdev`, `st_blksize` and `st_blocks`.
`nice` of the module `rydshift` runs on the calling thread, a worker of its own, through Node's
`os.setPriority`, as musl's `nice` moves a priority. `duplicate` of the module `rydshift` is
`F_DUPFD`: a duplicate is the same entry under another number of the worker's table, which holds
each standard stream the island has not closed, so a duplicate of one is the process's own and a
path under one is refused as under no directory. Which standard streams are open is a bit each in what the threads
share, and a closed one's number is the worker's to give the next descriptor. The worker starts
the children of the module `rydshift_process` with Node's `child_process` and keeps each until the
island has its wait status, made as the host's system makes one. A child is handed a file,
directory, socket or standard stream as it is; a pipe of the island's, and a regular file that
does not append, go through a pipe of the host's the worker pumps, so the pipe's ends stay counted
and the file's offset stays the island's, which the host's descriptor does not share. Where there
is no process, the island is given the root and every call on it fails as unsupported, as the
program's own do.

An island compiled for threads imports its memory: `Island.load` makes it shared and addressed by 64
bits, as large as the import section asks (`memory.ts`), and refuses one addressed by 32, and every
thread is a worker of the runtime's (`thread.ts`) over the same module and memory, started by the
spawner (`spawner.ts`), a worker that never waits, which each thread asks through a port
(`threads.ts`). Only the program's side starts the spawner (`spawning.ts`), so no worker module
imports one that starts it: a bundler refuses workers that start each other. Every read of a shared
memory asks for a view as large as it reads (`memory.ts`'s `buffer`), since another thread may have
grown it. The design, and where a thread may wait, is `docs/multithreading.md`.
