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

So `std::thread` and Rayon are never mapped onto workers. Workers are what `rydshift_browser`
offers for running code off the page's thread: a typed worker spawned from a Rust function,
with messages both ways through a codec, as explicit as a worker is in JavaScript.

## WebAssembly with threads

Threads are islands (`whitepaper.md` §5.16): code set aside for WebAssembly, compiled with the
`atomics` and `bulk-memory` features over a shared `WebAssembly.Memory`, each thread a worker
that instantiates the same module on the same memory. Every `Arc`, `Mutex` and atomic is then
the one value Rust says it is, and Rayon runs as itself, its work-stealing included.

## Open questions

- **Blocking the page's thread.** A browser does not let the page's main thread wait:
  `Atomics.wait` throws there. `JoinHandle::join`, a contended `Mutex` and Rayon's
  `install` all wait. Either such code is rejected where it would run on the main thread,
  or the island's entry runs on a worker and the page awaits it.
- **Cross-origin isolation.** Shared memory needs the page served cross-origin isolated
  (`Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy`). A build that uses threads
  must say so, and the runtime must report a page that is not isolated instead of failing.
- **Thread locals and statics.** Each thread's thread-locals are its own and every static is
  one value: the island's TLS setup has to run per worker before any Rust code does.

The issue tracking this is #39.
