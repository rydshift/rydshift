# Islands

What an island is compiled from, what crosses to it and how.

- `support.md`: the support every crate with islands stands on, and the probe written by hand.
- `functions/`: what is an island function, and what crosses to one and back, one concern to a
  file, which its `README.md` lists.
- `errors.md`: how an `io::Error` and a `dyn Error` cross.
- `system.md`: a WebAssembly island's standard library, C library and patched packages.
- `numbering.md`: how a WebAssembly island numbers its C library's constants as the program's
  target does.
