# Numbering

A program compiled for a unix target reads the numbers of its C library: `errno`, `libc::ENOENT`,
`libc::O_NONBLOCK`, `libc::AF_INET`. A WebAssembly island inside it calls WASI, whose numbering is
its own, so the island's C library and the `libc` crate it compiles take the program target's
numbers instead, and the C library translates each one where it crosses to the host and back.
`libc::ENOENT == io::Error::last_os_error().raw_os_error()` inside an island is what it is in the
program. A target outside the unix family keeps WASI's numbering, as no C library of the target's
gives one. So does a `no_std` crate that loads no `libc`, as nothing in it reads a number of the C
library.

## What is numbered

The names are `rydshift_ir/src/island/numbering/names.rs`, each with its family: the error numbers,
the open, status and access flags, `fcntl`'s commands and `FD_CLOEXEC`, the `AT_` flags, `poll`'s
events, socket kinds and flags, levels and protocols, options of each level, `shutdown`'s modes,
message flags, address families and `getaddrinfo`'s errors.

The driver reads the program target's value of each from the `libc` crate its standard library
links, evaluated by rustc (`rydshift_driver/src/resolve/numbering.rs`), and carries it in the
island's manifest. `island-toolchain`, whose crate is analysed for the machine, reads the
machine's in a session of rustc over an empty crate (`toolchain/host_numbering.rs`). A name the
target has no number for takes one no other name of its family has: a bit no other flag of its
family sets, or a number below or past the family's, so it is never mistaken for another.

## Where it is written

The island toolchain is kept per numbering (`toolchain/numbering/`): its root carries the
numbering's hash, and its sources are copied from the toolchain's kept sources and changed.

- wasi-libc's headers define each name as the island's value, and `wasi/rydshift_numbering.h`
  keeps WASI's beside it as `__RYDSHIFT_WASI_<NAME>`.
- `rydshift_numbering.c`, written from the numbering, translates each family: errors from WASI,
  flags both ways, families, levels, options, kinds, shutdown modes and message flags to WASI.
- The `__wasi_*` calls of wasi-libc give back the island's error, `openat` and `fcntl` translate
  the open and status flags, `poll` its events, and the host's own calls of wasi-libc's
  (`chdir`, `getcwd`, the `posix` ones) their errors. `errno.c`'s assertions that its errors are
  WASI's are removed.
- The island's sockets, file locks and system name (`sockets.c`, `files.c`, `system.c`) translate
  what they give the host and what it gives back: an address's family in each direction, and what
  `getsockopt` reads of `SO_ERROR`, `SO_TYPE`, `SO_DOMAIN` and `SO_PROTOCOL`.
- The `libc` crate the standard library vendors takes the island's values, and its `io::Error`
  numbers are the island's (`std`'s `sys::io::target_code`).

A session compiling the crates.io `libc` crate for an island rewrites its WASI constants with the
numbering written beside the island's target (`numbering.json`, `island/patched/`), so a crate of
the island's reads the numbers the C library writes.
