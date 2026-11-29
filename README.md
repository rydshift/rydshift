# rydshift

A Rust-to-TypeScript compiler. rydshift runs inside `rustc` as a compiler driver,
reads each function's typed THIR after type checking and borrow checking, and
lowers it to TypeScript. Generated code behaves like the Rust source: integer
widths and overflow, value semantics, pattern matching, `Option`/`Result`,
traits and generics, formatting, drops and panics all follow Rust. Where
JavaScript has no equivalent, the generated code calls `@rydshift/mirror`, a typed
runtime library.

The design and the translation decisions are in
[docs/whitepaper.md](docs/whitepaper.md).

> **Status: experimental.** Every construct the test suite covers matches native
> Rust output byte for byte, and anything the compiler cannot translate exactly is
> rejected with a diagnostic. Coverage of `std` grows from what real code uses.

## Example

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rect { width: f64, height: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rect { width, height } => width * height,
        }
    }
}

pub fn parse_side(input: &str) -> Result<u32, String> {
    let side: u32 = input.trim().parse().map_err(|_| format!("bad side: {input:?}"))?;
    Ok(side * 2)
}
```

compiles to (excerpt):

```typescript
import { U32, Str, Fmt, format, ok, err, panic, Result } from "@rydshift/mirror";
import type { ParseIntError, Formatter, FmtError } from "@rydshift/mirror";
export type Shape = {
	readonly tag: "Circle";
	radius: number;
} | {
	readonly tag: "Rect";
	width: number;
	height: number;
};
export const Shape = { area: function(self: Shape): number {
	let patternValue: Shape = self;
	let matched: boolean = false;
	let radius!: number;
	if (!matched && true && patternValue.tag === "Circle" && (radius = patternValue.radius, true)) {
		matched = true;
		return 3.141592653589793 * radius * radius;
	}
	// ...
} };
export function parseSide(input: string): Result<number, string> {
	Str.expect(input);
	const try_: Result<number, string> = Result.mapErr(U32.fromStr(Str.trim(input)), (_: ParseIntError): string => {
		// ... format!("bad side: {input:?}")
	});
	if (!try_.ok) {
		return err(try_.error);
	}
	const side: number = try_.value;
	return ok(U32.Mul.mul(side, 2));
}
```

`u32` parsing rejects what Rust rejects, `side * 2` panics on overflow like a
debug build, and the derived `Debug`, `Clone` and `PartialEq` impls are records
that generic code receives as dictionaries.

## How Rust maps to TypeScript

| Rust | TypeScript |
|---|---|
| `i8`..`i32`, `u8`..`u32`, `isize`, `usize`, `f32`, `f64` | `number`, with Rust's division, shifts, casts and overflow (panic or wrap, following the crate's `overflow-checks`); `f32` rounds through `Math.fround` |
| `i64`, `u64`, `i128`, `u128` | `bigint`, with the same overflow rules |
| structs, tuples, arrays, `Vec` | objects and arrays; `Copy` values, including the payloads of enums, `Option` and `Result`, are copied where Rust copies them |
| enums | string literal unions when fieldless, otherwise objects tagged by `tag` |
| `Option<T>` | `T \| null`, with a `Some` box only where `T` itself may be `null` (`Option<Option<T>>`, `Option<()>`) |
| `Result<T, E>` | `{ ok: true, value } \| { ok: false, error }` |
| `&mut` to a number, string or enum | a `Ref` cell; `&mut` to an object is the object |
| trait impls | records under the type (`Shape.Display`), passed as dictionaries for generic bounds |
| `&dyn Trait`, `Box<dyn Trait>`, `Rc<RefCell<dyn Trait>>` | a fat pointer `{ data, vtable }`, with supertrait dispatch, upcasting and drop glue |
| `async` blocks and functions | lazy futures polled by the program, like Rust |
| `Drop`, `Rc`, `RefCell` guards | drop glue that runs where Rust drops: scope end, the end of a temporary's statement, early return, `break` and `?` |
| `fn main` of a binary crate | an entry module that runs `main` and exits with Rust's status: 101 after a panic, 1 after printing a returned `Err`, or the `ExitCode` it returns |
| `panic!`, failed `unwrap`, out-of-bounds indexing | a thrown `RustPanic` with Rust's message |
| modules | one TypeScript module per Rust module, with relative imports |

## Requirements

- [pixi](https://pixi.sh). The pixi environment provides rustup, Deno and a C
  toolchain.
- `rust-toolchain.toml` pins the nightly and its `rustc-dev` component; rustup
  installs them on the first build. The driver links against that nightly's compiler
  crates, so it builds and runs only with that toolchain. `cargo rydshift`, the
  launcher, builds on stable: it installs the pinned nightly where it is missing and
  runs the driver with it. A back end is a plugin, installed with
  `cargo rydshift install <crate>` and named by a build's `backend` setting. In this
  repository `pixi run rydshift` runs the launcher with the driver and the plugins built
  from the tree, and `pixi run install:typescript` and `pixi run install:swift` install
  them.

## Usage

Build:

```bash
pixi run build
```

Compile a crate, one TypeScript module per Rust module:

```bash
pixi run rydshift build --backend typescript --manifest-path path/to/Cargo.toml --out out/
pixi run rydshift build --backend typescript -p my_crate --out out/      # one package of a workspace
```

A library's root module is `out/index.ts`, and its module `a::b` is
`out/a/b.ts`. A top-level library module named `index` or `bin`, followed by
any underscores, takes one more (`index` is `index_.ts`), so it collides with
neither. A binary's root module is
`out/bin/<name>.ts`, which runs `main` when executed:

```bash
deno run -A out/bin/my_tool.ts
```

A binary's code calls into the library of its package as Rust does, and its
generated code imports the library's modules from the same output.

Compile a single file, as a library or as a binary:

```bash
pixi run rydshift compile --backend typescript src/shapes.rs --out out/
pixi run rydshift compile --backend typescript --bin src/main.rs --out out/
```

Rust that TypeScript cannot express exactly (raw pointers, unions, memory layout
queries, `transmute`, SIMD, foreign functions) can only run as WebAssembly, which
is opt-in: set `islands = true` in a `rydshift.toml` beside the package manifest or
at the workspace root, or pass `--islands`. Without the opt-in such code is an error
that says so.

With it, `rydshift build` sets each function that has such code aside, compiles
the library once more with rustc for `wasm32-wasip1`, and writes the result
beside the generated code as `<crate>.wasm`: an island. The function is still
there in TypeScript, under its own name and signature, and calls into the
island. A panic in the island unwinds there, with every destructor run, and
goes on through the TypeScript as the panic it is; what the island prints
keeps its place in the program's output.

An island function is a function or a method of an impl that is not generic
or `async`. What it takes and returns crosses the boundary by value: numbers,
`bool`, `char`, `String`, `Vec`, arrays, tuples, `Option`, `Result`, `Box`, and
structs and enums of the crate made of those that have no destructor. A
parameter may be a shared borrow of any of them (`&str`, `&[T]`, `&T`,
`Option<&T>`), or a mutable one (`&mut T`, `&mut [T]`): what the function
changes through it is changed for the caller, also when the function panics.
Closures, trait objects and other collections do not cross yet, and a function
that needs an island and takes one is an error that says so. A private helper
that only island code calls can take anything: it is compiled into the island
and never called from TypeScript.

A struct, enum or union with a raw pointer or a union in it keeps its values in
the island. TypeScript holds each by a handle, and the island drops the value,
running its destructor, when TypeScript lets go of it. Whatever reads or builds
its fields is an island function; code that only moves the value, lends it or
keeps it in a collection is translated. A handle crosses as `T`, `&T` or
`&mut T`, and comes back as `T`, `&T`, or in an `Option` or a `Result`. A type
like that which is `Copy` or generic keeps its values inside the island. Its
`Debug` and `Display` run in the island, with the formatter's options.

`usize` and `isize` do not cross, because a pointer is 32 bits in the island,
and a layout query whose answer is different there stops the build. A binary's
island is the program's: its library's island functions run in it too, so the
program has one copy of each static. `rydshift compile` builds a file's island
from a package it writes under `RYDSHIFT_COMPILE_DIR`, or `rydshift/compile`
in the user's cache directory.

The first island build of a target directory compiles the standard library for
the island's target, which takes a minute and fetches its dependencies. The
loader uses top-level `await` and WebAssembly exception handling, so an island
needs a current browser or runtime.

Functions that need no island can be put in one by path, for instance where
Rust compiled to WebAssembly is faster than the translation:

```toml
backend = "typescript"
islands = true

[island]
functions = ["codec::tables::decode", "codec::tables::Table::lookup"]
modules = ["codec::simd"]
```

A path that names nothing, names several items, or names a constant, a static
or a generic function is an error.

The compiler reports anything it cannot translate exactly as an error at the
offending span. A crate whose island cannot be built has no output at all. A
module with an error is left out of the output and the build
fails; the modules without one are still written. Generated code
imports `@rydshift/mirror` (from npm) and type-checks under TypeScript 7 with
`strict`, `noUncheckedIndexedAccess` and `exactOptionalPropertyTypes`.

## Testing

```bash
pixi run test          # build, then the parity suite
pixi run test:verbose  # the same, with full diagnostics and diffs
pixi run test:mirror   # the runtime library's own tests
pixi run test:unit     # Rust unit tests
```

The parity suite is a conformance runner: for each back end it compiles each
fixtures crate with rydshift, has the back end check the output (TypeScript
type-checks it with TypeScript 7), then runs every `main` and `panic_case_*`
entry both natively and through the back end (Deno, for TypeScript) and compares
stdout and stderr byte for byte, the exit code, and the panic message. It also compiles each program in `tooling/fixtures/fail/`
and checks that rydshift rejects it with exactly the diagnostics its `//~ ERROR`
comments name, each at its line. Pass module names to run a subset:
`./target/debug/test-runner strings iterators`, and `--backend <name>` for one back end.

## Project structure

```
rydshift_driver/     the compiler: a rustc driver
  src/driver/        command line, cargo integration, rustc callbacks, island builds
  src/resolve/       rustc's THIR to the Rydshift IR, and what each item needs
rydshift_ir/         the IR, independent of rustc and of the output language, and
                     the contract a back end implements
  src/island/        what a back end cannot express, what is set aside for it,
                     and the exports that reach it
rydshift_typescript/ the TypeScript back end: prints the IR through an oxc AST
mirror/typescript/   @rydshift/mirror, the runtime library
rydshift_island/     the Rust every island is compiled with
rydshift/            the platforms for translated Rust: web, the browser's API generated
                     from its WebIDL, with listeners, timers, fetch and storage
tooling/             conformance runner, the native fixture probe, and browser/, the
                     generator of the bindings of rydshift::web
tooling/fixtures/    the parity fixtures crate, islands/ for functions set aside,
                     wrapping/ without overflow checks, edition2021/ for the
                     older edition, and fail/ for rejected programs
tooling/testground/  the parity suite, and projects built as a user's would be: a page
                     in three browser engines, and Apple apps driven by XCUITest
docs/                whitepaper and design notes
```

## License

MIT
