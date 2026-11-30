# Threads and data parallelism

Rust's threads share memory: a thread borrows what its scope lends it, holds `Arc`s to what
others hold, and locks the same `Mutex` as they do. Rydshift translates a program only where
the TypeScript does exactly what the Rust does, and that rules out the obvious mapping.

## Not workers

A Web Worker shares no memory with the page. Handing it a closure means copying what the
closure captures, so every `Arc` becomes a copy of its own, every lock guards a different value,
and a thread that writes through a shared reference writes into a copy nobody reads. A worker
pool that approximates Rayon's `par_iter` has the same flaw for anything but pure functions of
copied data, and the compiler cannot tell those apart from the rest at the call.

So `std::thread` and Rayon are never mapped onto workers. Workers are what `rydshift::web`
offers for running code off the page's thread: a typed worker spawned from a Rust function,
with messages both ways through a codec, as explicit as a worker is in JavaScript.

## WebAssembly with threads

Threads are islands (`whitepaper/catalog-library.md` §5.16). Anything of `std::thread` but a thread's own
statics, `yield_now` and `panicking`, and anything of the channels of `std::sync::mpsc`,
`Condvar` and `Barrier`, which only block on one thread, is a need of its own, so a function that spawns, joins,
sleeps or asks which thread it is on is set aside, as is a type that holds a `JoinHandle`. An
island with any of them is compiled for `wasm64-wasip1-threads`: atomics, and a memory the
island imports instead of exporting. Every `Arc`, `Mutex`, channel and atomic is then the one
value Rust says it is, in the one memory every thread has, and a crate built on them, Rayon
included, runs as itself. A program's island holds what its crates set aside, so one crate
with threads compiles the program's island for them.

An island's atomics are as wide as those of the target the crate was analysed for, so
`target_has_atomic` answers in the island as it did there (`Manifest::atomic_width`). rustc's
WebAssembly targets have no atomics of 128 bits, so where the analysed target has them the target
an island is compiled for declares them (`driver/island/toolchain/spec.rs`, and
`driver/island/target.rs` for a target of rustc's own), and the island toolchain is kept for
each width. LLVM makes each operation of an
`AtomicU128` or `AtomicI128` a call of an `__atomic_*_16` function, which the island's support
implements behind one lock in the shared memory (`rydshift_island/src/wide_atomics.rs`), each
crate of the island writing them weakly. An operation behind a lock is as indivisible and as
ordered as Rust says an atomic's is.

The runtime reads the size of that memory from the island's import section and makes it
shared and addressed by 64 bits, before any instance exists. A thread is `wasi-threads`' `thread-spawn`: a worker of
the runtime's (`island/thread.ts`) instantiates the same module over the same memory and calls
`wasi_thread_start` with the thread's id. Only the program's instance runs `_initialize`. A
memory one thread grew is not yet as large in another's view of it, so every read the host
makes of it asks for a view large enough (`island/memory.ts`).

### Who starts a thread's worker

A thread that spawns another is usually about to wait for it, and a page starts a worker only
once the thread that made it goes back to its event loop. So no thread of an island starts a
worker itself: each asks the spawner (`island/spawner.ts`), a worker that never waits, through
a port. Where there is a process, a worker starts whatever its maker does next, so the
program's thread starts the workers of the threads it spawns itself, as a worker started by a
worker can take far longer to begin (Deno's take a second), and hands the spawner the port of
each. The spawner runs only while a thread does, so that it keeps no process alive: the count of running threads is a word
of shared memory, and the spawner closes itself by swapping that count from nought to closed,
which the program's thread swaps back to start the next one. On a page the spawner starts with
the island and runs as long as it does.

### Where a thread may wait

A page's main thread may not wait: `Atomics.wait` throws there, so a `join`, a contended lock
or a sleep cannot run on it. Firefox lets WebAssembly wait there anyway, and then the workers it
waits for never start, since it loads a worker's script through that thread. An island with
threads loads anywhere memory can be shared, and on a thread that may not wait it starts no
thread, so nothing of it waits for one: a call that would start a thread or sleep there aborts
the program with that reason. A program that uses threads runs its island in a worker, where
`rydshift::web`'s `worker` module puts it, and the page talks to it through messages.

Shared memory needs the page served cross-origin isolated
(`Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`).
An island with threads loaded on a page that is not refuses to load, saying so.

### Ending

A thread's panic prints as Rust's hook prints it, and its `join` gives the payload; only the
thread running an island function for its caller keeps its panics to itself, since the program
reports what reaches it. A thread that aborts aborts the process. A binary ends its process when
`main` returns, whatever threads still run, as Rust's does. An island's own main thread never
exits, so as the program's main thread ends the host has the island run what wasi-libc runs as a
thread exits (`end_main_thread`, `__pthread_tsd_run_dtors`): the destructors of the thread's
keys, the standard library's among them, which drop each `thread_local!` value the island made
on that thread, as Rust drops a main thread's at exit. `std::process::exit` on a thread the
island spawned cannot end the process with its status: the program's thread may be waiting in
the island where nothing reaches it, and a worker ends only itself. It aborts, saying why.

The thread that calls into an island has no name there: std names a thread `main` only in
the startup that runs a binary's `main`, which an island, called into and never run, does not
run. Natively the thread a binary's `main` runs on is `main`.

Deno and browsers have the workers this needs. Node's `worker_threads` are not Web Workers, and
an island with threads refuses to load there.
