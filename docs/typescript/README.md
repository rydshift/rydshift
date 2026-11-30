# The TypeScript back end

The back end, its runtime `@rydshift/mirror`, and the kernels it calls.

- `back-end.md`: what `rydshift_typescript/` generates.
- `runtime.md`: how `mirror/typescript/` is laid out, its generated modules, thread locals and panics.
- `iterators.md`: the runtime's iterators.
- `generics.md`: what generic code is handed: records, layouts, functions and hashers.
- `library.md`: the standard library's collections, text, files, formatting and io.
- `islands.md`: how the runtime hosts an island.
- `browser.md`: the platform, workers and their messages.

## Kernels

`kernels/` is the package's second entry (`@rydshift/mirror/kernels`): its `Kernels` are the float
functions of `num/libm/` the port computes slowest, as Rust's own compiled to WebAssembly, carried
as text in the generated `kernels/bytes.ts` and compiled as the entry loads, so nothing is fetched.
A build with WebAssembly calls those in place of the port (`rydshift_typescript/src/kernels.rs`,
`runtime/kernels.rs`: which functions, and their names), and one without is told which it calls.
Nothing else imports the entry.

## `mirror/runtime_kernels/`

What the kernels are compiled from, and `embed.ts`, which writes them into the runtime: `pixi run
build:kernels`, which `build:mirror`, `test` and `test:mirror` run first. One export for each
kernel, Rust's own function. A function joins it where the port is much slower than it in
`tooling/oracles/std_oracle/benchmark.ts`, and where a faster port can be written exactly, that
comes first.
