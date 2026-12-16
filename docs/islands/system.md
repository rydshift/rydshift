# The system of a WebAssembly island

How the standard library, the C library and the packages an island is compiled from are changed, so
they do what the program does.

A WebAssembly island's hash tables are the program's (`toolchain/tables/`). hashbrown reads control bytes in the group
of the target the crate was analysed for, which `--cfg rydshift_table_group` names to the standard
library as it is compiled (`group.rs`, `exact.rs.txt`): a portable group of that target's width and
masks where it has a vector one, so a map's room and where it puts each entry are the analysed
target's. A map of `RandomState` keeps its entries in the order they were inserted
(`ordered.rs`, `ordered.rs.txt`), as a translated one does: an entry takes the next bucket, so every
walk of the buckets goes in that order, and lookups go through an index of the entries' hashes
kept after the control bytes, with the top bit of `growth_left` marking such a table. It grows,
shrinks and makes room as the TypeScript runtime's `InsertedStore` does, hashing every entry before
any moves, and `RandomState` hands over its keys and is made from them (`rydshift_keys`,
`rydshift_from_keys`, unstable under `rydshift_tables`), which only an island built on this
standard library is compiled to call (`--cfg rydshift_tables`). Every edit keeps the lines it is on,
so no panic of the library moves from where Rust reports it. The library's files are named as rustc's
build names them, and its sysroot links to the toolchain's `rust-src` (`toolchain/placed.rs`), so a
panic inside it is at the path Rust gives. What these change is hashed into where the island
toolchain is kept, with where the toolchain's source is, so a change to them builds the toolchain
again.

A WebAssembly island reaches the program's file system, sockets, working directory and child
processes as a program compiled for a Unix does. Its target is WASI's first version, whose calls
carry every descriptor, with the environment `p2`, so the standard library, its C library and
crates such as mio, socket2 and tokio take the paths of a system with sockets. The program's own
crates, those of its workspace and of paths beside it, are compiled for the system they were
analysed for, so a function behind `cfg(unix)` is the one the analysis read (`island/system.rs`):
rustc is given that system's cfgs, and each predicate of their source that names one of WASI's
alone reads as false. What their dependencies' macros write asks of both systems, and so does what
Cargo gives a system alone: a dependency under `[target.'cfg(unix)'.dependencies]` is not there,
which the island's build says. The processor is the island's, so a function behind a `target_arch`
the island lacks has no export, which is refused. The standard library
is patched to keep the first version's calls for its arguments, its randomness and its descriptors
(`toolchain/second.rs`): the bindings of the second version's interfaces compile for 32-bit
addresses only. Its C library, a fork of wasi-libc (`toolchain/wasi-libc.patch`), keeps the first
version's calls and gives the second's socket interface and constants, made over the host's module
`rydshift_sockets` (`toolchain/sockets.c`); the working directory is the process's, which `getcwd`
and `chdir` ask the host for, every path is under the root, a file and a directory are created
with the mode `open` and `mkdir` are given, under the host's umask, a file's status is the host's
whole status of it, its owner, group, device and blocks included, its mode and owner are set as
the host's are, `F_DUPFD` and `dup` ask the host for a duplicate (it declares no `dup2` or
`dup3`: the standard streams are the program's own, which an island cannot put another descriptor
in place of), and `nice` moves the calling thread's priority as the host's system does. A build
script's C is compiled against that library with `toolchain/forced.h` included first: a library of
the BoringSSL family, AWS-LC among them, takes WASI to have no sockets or threads and drops its
locks, and keeps both in an island, its locks where the target has threads. Its standard library
compiles unix's process code and `std::os::unix::process`, whose children the host starts, waits on
and signals through the module `rydshift_process` (`toolchain/process.rs`), with pipes made through
`pipe2`; a wait status is read as the host's system lays one out. What a child is made with in a
process of its own before its program runs, supplementary groups, a process group, another root or
code of `pre_exec`, no host gives, and `exec`, which would replace the island's process, no host
does: each fails as unsupported. It compiles `std::os::unix::fs` too, with the status of a file
read from the C library's (`toolchain/unix_fs.rs`), so a copy keeps its source's permissions and
`chown`, `fchown` and `lchown` set the host's owners; no host makes a FIFO or changes its root, and
`mkfifo` and `chroot` fail as unsupported. A file's five locks are `flock`'s, which the C library
asks the host for (`toolchain/files.c`): the host takes each on the open file through a handle the
descriptor's entry keeps until the open file is closed, and a lock that waits does so off the
worker, as Deno's `lock` waits on its own threads (`island/system/locks.ts`). Node takes none,
and each fails there as unsupported, as Rust's library does on a system without `flock`. It compiles `std::os::unix::net` too
(`toolchain/unix_net.rs`), with the `libc` crate it is compiled with given the Unix family's
address and `socketpair`, and an address's storage as large as the C library's: a stream socket at
a path or an abstract name, which its listener leaves the file of as Linux does, and connected
pairs of streams and of datagrams. No host binds a Unix datagram socket to a name, so making one
other than a pair's fails as unsupported, and a stream socket bound to a name of its own connects
to none. A datagram socket joins and leaves groups of both versions, and takes the limits and the
loop of their datagrams, with the system's error for what it refuses, which the host works out
where Deno gives every failure as `EINVAL` (`island/system/multicast.ts`); Deno takes no multicast
limit of 0, which fails there. `hostname` and `available_parallelism` are the host's
(`toolchain/system.c`). `home_dir` takes `HOME`, then the account's home as the
host finds it, `current_exe` is the program's file, and `split_paths` and `join_paths` work at
unix's `:`. mio, tokio, dirs-sys, rustix and ring assume less of a WASI system than the island's host
gives, so the island compiles their WASI code as Unix's (`island/patched/`): mio and tokio wake a
thread waiting in `poll` through a pipe, tokio's runtime of many threads is not refused and its TCP
stream has the descriptor `socket2` reads its options through, dirs-sys reads the account's
directories, rustix has `nice`, ring reads its randomness through getrandom, as it does on WASI
for 32-bit memory, the `libc` crate numbers its constants as the island's C library does
(`numbering.md`), and rustls-platform-verifier trusts the system's certificates, which
rustls-native-certs reads where openssl-probe finds them on Linux. A dependency a manifest gives
unix alone is given WASI too where the island needs it: rustls-platform-verifier's and
rustls-native-certs's are, by copies of the two packages under the island's target directory with
their manifests replaced (`island/copies.rs`), which cargo takes in place of crates.io's and
resolves into a lockfile of the island's own, leaving the package's untouched. surrealdb's packages
take the wasm family for the browser: on it a process has no id, events run one after another,
DNS is not asked and there are no cloud buckets, GraphQL or remote engines. Their copies read every
`target_family = "wasm"` of their sources and manifests as the wasm family other than WASI, and
surrealdb's build script likewise, so the island compiles their native code, as the program has it. What is written into a crate is written into its copy, at the places the copy has what the analysis
read (`island/written.rs`). wasmtime has no layer of its own for WASI and asks its embedder for one, which
the island writes into it (`island/wasmtime_platform.rs.txt`): its thread-local slots are the
standard library's, and its virtual memory, which its pooling allocator, shared memories and stacks
of stack switching need, is the allocator's, zeroed and never protected. It keeps the defaults it
has where there is no virtual memory, so each instance's memory is reserved no further than it
grows, and it compiles WebAssembly to Pulley, its interpreter, which checks every access itself.
Each patch names the text it replaces and how many times, and a version of a crate that holds it
another number of times is refused, saying so. The island's build is kept under a stamp that holds
every patch, so a change to one compiles the island again, as cargo sees no file or flag of the
crate change. Under the same stamp, a crate whose exports or hosted records changed since the last
build is removed from the island's target directory, so cargo compiles it again with what is
written into it, and so are the package's own when the driver was rebuilt (`island/units.rs`). A
workspace's islands share their dependencies (`docs/building.md`). What is written into a crate is on no disk, so rustc's list of
dependencies leaves it out, or cargo would compile the crate every time (`island/dep_info.rs`).
