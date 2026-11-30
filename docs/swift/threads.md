# Threads, input and output

## Threads

Threads are Swift's own (`capabilities.rs` expresses `Need::Threads`): `std::thread` is the
runtime's `Threads`, its handles, scopes and builders (`calls/threads.rs`, `types/threads.rs`), a
thread's closure, or a scope's, the `Owning` it is where it owns a value with glue, which the
runtime drops once it returns, and handed the glue of what it gives, which the runtime runs where
nothing joins it, or its panic's payload, and the `io::Error` a builder's spawn gives where the
system refuses the thread the runtime's `IoError` of its code, written as Rust's `Repr` writes one
(`io/IoError.swift`). It also holds a kind, a simple message as `available_parallelism` gives one
(`thread/Parallelism.swift`), or an owned `dyn Error`; its constructors, inspection, formatting,
source and conversion from `ErrorKind` are Rust's.

The error a thread gives is what `thread::spawn` panics with as Rust's `expect` does; an atomic of a
`bool` or an integer, of 128 bits too, is the runtime's `RustAtomic` over the `Synchronization`
module's, and a bound by `AtomicPrimitive` Swift's requirement that the type is a `RustAtomicValue`
(`witnesses/atomics.rs`); once a thread has started, every `MutSlice` reads and writes its elements
under one lock (`slice/SharedElements.swift`), as threads may be lent disjoint parts of one vector
and a Swift array is not written from two at once; a `thread_local!` is a static of the runtime's
`LocalKey` over its initializer and, where its value has glue, that glue (`items/constants.rs`), a
`const { .. }` one's made for a `set` to replace and drop rather than stand in for: each thread
drops its values as it exits, the last made first and those a destructor makes too, before its join
returns, and the thread that ends the process drops its own as the C library's `exit` does
(`ThreadState` in `thread/RustThread.swift`), a key whose value is dropped giving no value from then
on; `catch_unwind`, `resume_unwind`, `panic_any` and the panic hook are the runtime's
(`calls/unwind.rs`), a payload of `panic_any` the `DynAny` of a box that owns the value, dropped
where Rust drops its `Box<dyn Any + Send>`; a panic reports where Rust does
(`docs/panic-locations.md`). Code of the main actor's starts threads as any code does.

## Input and output

A handle of standard output or standard error holds nothing, and its lock is the stream's reentrant
monitor, taken where `lock` is called and released as the lock is dropped, so another thread's
`print!` waits for it as Rust's does; `io::Write`'s `write`, `write_fmt`, `write_all` and `flush` on
either write as `print!` does and give the stream's refusal back as its `IoError`
(`io/Streams.swift`).

Any other writer goes through an `IoWriteWitness`, whose protocol extension is Rust's `write_all`
and `write_fmt`: a crate's impl, the runtime's `VecWrite`, `VecDequeWrite`, `SliceWrite` (a `&mut
[u8]`, which each write leaves to what it did not fill), `StdoutWrite` and `StderrWrite`,
`MutRefIoWrite` and `BoxIoWrite` for what a borrow or a box holds, and `DynIoWrite.Write` for a `dyn
Write` (`io/Write.swift`, `io/DynIoWrite.swift`). A `BufWriter` and a `LineWriter` are made with the
witness of the writer they wrap and keep its functions, which their writes and their drop reach it
by, so the drop flushes through it unless that writer panicked (`io/BufWriter.swift`,
`io/LineWriter.swift`); a `BufReader` reads through the witnesses of what it wraps
(`io/BufReader.swift`).

## Addresses

An address is the runtime's: `Ipv4Addr` and `Ipv6Addr` hold their bits as a `UInt32` and a
`UInt128`, `IpAddr` and `SocketAddr` are enums of what they may hold, and a socket address is set
through the `MutRef` that borrows it; each parses as `core::net`'s parser reads and hashes the bytes
Rust's `Hash` writes (`net/`).
