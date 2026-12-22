# rydshift

A compiler from Rust to other languages. rydshift runs inside `rustc` as a compiler
driver, reads each function's typed THIR after type checking and borrow checking,
resolves it to an IR of its own, and hands that IR to a back end, a plugin that
writes an output language. Two back ends are complete: TypeScript and Swift.
Kotlin and C# are stubs a build can name, which refuse every crate.

Generated code behaves like the Rust source: integer widths and overflow, value
semantics, pattern matching, `Option`/`Result`, traits and generics, formatting,
drops and panics all follow Rust. Where the output language has no equivalent,
the generated code calls the back end's runtime library. Anything that cannot be
translated exactly is an error at its span, never an approximation.

The design and the translation decisions are in
[docs/whitepaper](docs/whitepaper/README.md).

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

compiles to TypeScript (excerpt):

```typescript
import "./shapes.std-locations.ts";
import { U32, F64, Str, Fmt, format, ok, err, panicLiteral, Result, RefRecord, Location } from "@rydshift/mirror";
import type { ResultType, Arguments, Argument, ParseIntErrorType, FormatterType, FmtErrorType, LocationType } from "@rydshift/mirror";
const panicSite0 = Location.at("src/shapes.rs", 18, 8);
export type Shape = {
	readonly tag: "Circle";
	radius: number;
} | {
	readonly tag: "Rect";
	width: number;
	height: number;
};
export const Shape = { area: function(self: Shape): number {
	let matched: boolean = false;
	let radius!: number;
	if (!matched && true && self.tag === "Circle" && (radius = self.radius, true)) {
		matched = true;
		return 3.141592653589793 * radius * radius;
	}
	// ...
} };
export function parseSide(input: string): ResultType<number, string> {
	const try_: ResultType<number, string> = Result.mapErr(U32.fromStr(Str.trim(input)), (_: ParseIntErrorType): string => {
		// ... format!("bad side: {input:?}")
	});
	if (!try_.ok) {
		return err(try_.error);
	}
	const side: number = try_.value;
	return ok(U32.mul(side, 2, panicSite0));
}
```

and to Swift (excerpt):

```swift
import RydshiftMirror

public enum crate {
    public enum Shape {
        case Circle(radius: Swift.Double)
        case Rect(width: Swift.Double, height: Swift.Double)
        // ...
    }

    public static func parse_side(_ input: RydshiftMirror.Str) throws(RydshiftMirror.Panic) -> RydshiftMirror.RustResult<Swift.UInt32, RydshiftMirror.RustString> {
        // ...
        let value_3: RydshiftMirror.RustResult<Swift.UInt32, RydshiftMirror.RustString> = try RydshiftMirror.Integer<Swift.UInt32>.fromStr(input.trim()).mapErr(called_closure_0)
        if !value_3.isOk {
            return .err(value_3.errValue)
        }
        let side: Swift.UInt32 = value_3.okValue
        return RydshiftMirror.RustResult<Swift.UInt32, RydshiftMirror.RustString>.ok(try RydshiftMirror.Integer<Swift.UInt32>.mul(side, (2 as Swift.UInt32), at: RydshiftMirror.Location(file: "src/shapes.rs", line: (18 as Swift.UInt32), column: (8 as Swift.UInt32))))
    }
}

extension crate.Shape {
    public static func area(_ this: crate.Shape) throws(RydshiftMirror.Panic) -> Swift.Double {
        let value: crate.Shape = this
        block: do {
            block_1: do {
                if !(value._variant == (0 as Swift.Int)) {
                    break block_1
                }
                let radius: Swift.Double = value._Circle_radius
                return ((3.141592653589793 as Swift.Double) * radius) * radius
            }
            // ...
        }
    }
}
```

In both, `u32` parsing rejects what Rust rejects, `side * 2` panics on overflow
like a debug build, at the location Rust reports, and the derived `Debug`,
`Clone` and `PartialEq` impls are records (TypeScript) or witnesses (Swift) that
generic code receives as dictionaries.

## Back ends

| | TypeScript | Swift |
|---|---|---|
| Output | one ES module per Rust module | one Swift module per crate, a file per Rust module |
| Runtime | `@rydshift/mirror` (`mirror/typescript/`) | `RydshiftMirror` and `RydshiftApple`, SwiftPM (`mirror/swift/`), and a runtime for programs that abort on a panic (`mirror/swift-aborting/`) |
| Checked with | TypeScript 7, `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes` | `swiftc` 6.4, with a warning a failure |
| Islands | WebAssembly, `wasm64-wasip1`, or `wasm64-wasip1-threads` where one runs threads | native static libraries the program links |
| Platform | `rydshift::web`, the browser's API from its WebIDL | `rydshift::apple`: Core Graphics, Foundation, AppKit, UIKit and SwiftUI on macOS, iOS and Mac Catalyst |

How each lowers Rust is in [docs/typescript](docs/typescript/README.md) and
[docs/swift](docs/swift/README.md); their runtimes in the same and
[docs/swift-runtime.md](docs/swift-runtime.md); the platforms in
[docs/platforms.md](docs/platforms.md) and [docs/apple.md](docs/apple.md).

### How Rust maps to TypeScript

| Rust | TypeScript |
|---|---|
| `i8`..`i32`, `u8`..`u32`, `f32`, `f64` | `number`, with Rust's division, shifts, casts and overflow (panic or wrap, following the crate's `overflow-checks`); `f32` rounds through `Math.fround` |
| `isize`, `usize` | `number` while it is a safe integer and `bigint` past that, with the same overflow rules |
| `i64`, `u64`, `i128`, `u128` | `bigint`, with the same overflow rules |
| structs, tuples, arrays, `Vec` | objects and arrays; `Copy` values, including the payloads of enums, `Option` and `Result`, are copied where Rust copies them |
| enums | string literal unions when fieldless, otherwise objects tagged by `tag` |
| `Option<T>` | `T \| null`, with a `Some` box only where `T` itself may be `null` (`Option<Option<T>>`, `Option<()>`) |
| `Result<T, E>` | `{ ok: true, value } \| { ok: false, error }` |
| `&mut` to a number, string or enum | a `Ref` cell; `&mut` to an object is the object |
| trait impls | records of their methods (`impl0`), passed as dictionaries for generic bounds |
| `&dyn Trait`, `Box<dyn Trait>`, `Rc<RefCell<dyn Trait>>` | a fat pointer `{ data, vtable }`, with supertrait dispatch, upcasting and drop glue |
| `async` blocks and functions | lazy futures polled by the program, like Rust |
| `Drop`, `Rc`, `RefCell` guards | drop glue that runs where Rust drops: scope end, the end of a temporary's statement, early return, `break` and `?` |
| `fn main` of a binary crate | an entry module that runs `main` and exits with Rust's status: 101 after a panic, 1 after printing a returned `Err`, or the `ExitCode` it returns |
| `panic!`, failed `unwrap`, out-of-bounds indexing | a thrown `RustPanic` with Rust's message and location, or an abort under `panic = "abort"` |
| modules | one TypeScript module per Rust module, with relative imports |

### How Rust maps to Swift

| Rust | Swift |
|---|---|
| integers and floats | Swift's own fixed-width types, with Rust's arithmetic, casts and overflow through the runtime (`Integer<UInt32>.mul`) |
| structs, enums | Swift structs, and Swift enums whose variants' fields are reached through accessors (`_Circle_radius`) |
| modules | caseless enums: Rust's `crate::a::b` is Swift's `crate.a.b` |
| trait impls | witnesses (`impl0: DebugWitness`), passed to generic code for its bounds |
| `&mut` whose borrow ends with the call | `inout`; otherwise the runtime's `MutRef` |
| `panic!`, failed `unwrap`, out-of-bounds indexing | a typed `throws(Panic)` with Rust's message and location, or an abort under `panic = "abort"` |

## Installing

```bash
cargo install --locked cargo-rydshift        # the launcher, on stable Rust
cargo rydshift install rydshift_typescript   # a back end: rydshift_typescript or rydshift_swift
```

The launcher installs the nightly the driver is built against, with rustup, and the driver itself
the first time a build needs them. Generated TypeScript imports the runtime from JSR
(`deno add jsr:@rydshift/mirror`), and generated Swift imports it from
[mirror-swift](https://github.com/rydshift/mirror-swift), or, for a program that aborts on a panic,
[mirror-swift-aborting](https://github.com/rydshift/mirror-swift-aborting). Rust that calls the browser or Apple's frameworks depends on the
`rydshift` crate, with a feature per platform.

```bash
cargo rydshift build --backend typescript     # writes target/rydshift/typescript/
```

## Requirements

To build this repository:

- [pixi](https://pixi.sh). The pixi environment provides rustup, Deno, Node and a C
  toolchain.
- For the Swift back end, Swift 6.4 or later; `.swift-version` pins it for swiftly.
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

In this repository `pixi run rydshift` is `cargo rydshift` built from the tree. Build:

```bash
pixi run build
```

Compile a crate, naming the back end with `--backend` or in a `rydshift.toml`
beside the manifest (`backend = "swift"`); a build that names none is an error:

```bash
pixi run rydshift build --backend typescript --manifest-path path/to/Cargo.toml --out out/
pixi run rydshift build --backend swift -p my_crate --out out/      # one package of a workspace
pixi run rydshift build --backend swift --workspace --out out/      # every package, each in out/<package>/
```

Without `--out` a build writes to `rydshift/<backend>/` in the package's target directory, or
`rydshift/workspace/<backend>/` with `--workspace`, emptied first, and says where it wrote. The
packages of a workspace built together share each dependency they have with the same features,
analysed and compiled once. For TypeScript a library's root module is `out/index.ts`, its module `a::b` is
`out/a/b.ts`, and a binary's root module is `out/bin/<name>.ts`, which runs `main`
when executed (`deno run -A out/bin/my_tool.ts`). For Swift a library's root module
is `out/lib.swift`, its module `a::b` is `out/a.b.swift` (a Swift module rejects two
files of one name), and a binary's root module is `out/bin/<name>.swift`. A
top-level module whose name a root file or directory takes, followed by any
underscores, takes one more (`index` is `index_.ts`, `lib` is `lib_.swift`). A binary's code calls
into the library of its package as Rust does, and imports it from the same
output.

Compile a single file, as a library or as a binary:

```bash
pixi run rydshift compile --backend typescript src/shapes.rs --out out/
pixi run rydshift compile --backend swift --bin src/main.rs --out out/
```

Package a library for the registry, as a JSR package or a SwiftPM package:

```bash
pixi run rydshift package --backend typescript --manifest-path path/to/Cargo.toml --name @scope/name --out out/
```

Without `--out` a package is written to `rydshift/package/<backend>/` in the target directory.

What a build reads from `rydshift.toml`, the translation decisions it can set, how
crates link and how dependencies and the registry work is
[docs/building.md](docs/building.md).

### Islands

Rust that the output language cannot express exactly (raw pointers, unions,
memory layout queries, `transmute`, SIMD, foreign functions) can only run as Rust
compiled for a target of its own, which is opt-in: set `islands = true` in
`rydshift.toml`, or pass `--islands`. Without the opt-in such code is an error
that says so.

With it, `rydshift build` sets each function that has such code aside and
compiles the library once more with rustc: for TypeScript to WebAssembly
(`<crate>.wasm`, loaded by `<crate>.island.ts`), for Swift to a native static
library (`<crate>.island.a`). The function is still there in the generated code,
under its own name and signature, and calls into the island. A panic in the
island unwinds there, with every destructor run, and goes on through the
generated code as the panic it is; what the island prints keeps its place in the
program's output.

An island function is a function or a method of an impl that is not generic or
`async`. What it takes and returns crosses by value: numbers, `bool`, `char`,
`String`, `Vec`, arrays, tuples, `Option`, `Result`, `Box`, and structs and enums
of the crate made of those that have no destructor, or borrows of them. A type
with a raw pointer or a union in it keeps its values in the island, and the
generated code holds each by a handle. Functions that need no island can be put
in one by path, for instance where Rust compiled to WebAssembly is faster than
the translation:

```toml
backend = "typescript"
islands = true

[island]
functions = ["codec::tables::decode", "codec::tables::Table::lookup"]
modules = ["codec::simd"]
```

What crosses and how is [docs/islands/](docs/islands/README.md); how an island is
built, and the toolchain its first build makes, is
[docs/building.md](docs/building.md).

The compiler reports anything it cannot translate exactly as an error at the
offending span. A crate whose island cannot be built has no output at all. A
module with an error is left out of the output and the build fails; the modules
without one are still written.

## Testing

```bash
pixi run test          # build, then the parity suite for every back end
pixi run test:verbose  # the same, with full diagnostics and diffs
pixi run test:mirror   # the TypeScript runtime's own tests
pixi run test:mirror-swift # the Swift runtime's own tests
pixi run test:unit     # Rust unit tests, and the gates on the tree
pixi run verify        # every check
```

The parity suite is a conformance runner: for each back end it compiles the
testground's packages with rydshift, has the back end check the output, then runs
every `main` and `panic_case_*` entry both natively and through the back end
(Deno for TypeScript, a compiled Swift program for Swift) and compares stdout and
stderr byte for byte, the exit code, and the panic message. It also compiles each
program in `tooling/fixtures/fail/` and checks that rydshift rejects it with
exactly the diagnostics its `//~ ERROR` comments name, each at its line, and runs
the testground's projects: a page in Chromium, Firefox and WebKit, and Apple apps
driven by XCUITest. Pass module names to run a subset:
`./target/debug/test-runner strings iterators`, and `--backend <name>` for one
back end. The rest is [docs/testing.md](docs/testing.md).

## Project structure

```
cargo-rydshift/      cargo rydshift, the launcher: installs the toolchain, the driver
                     and plugins, and runs the driver
rydshift_driver/     the compiler: a rustc driver
  src/driver/        command line, cargo integration, rustc callbacks, island builds
  src/resolve/       rustc's THIR to the Rydshift IR, and what each item needs
rydshift_ir/         the IR, independent of rustc and of the output language, the
                     contract a back end implements and the plugin protocol
rydshift_typescript/ the TypeScript back end: prints the IR through an oxc AST
rydshift_swift/      the Swift back end
rydshift_kotlin/     stub back ends, which refuse every crate
rydshift_csharp/
mirror/typescript/   @rydshift/mirror, the TypeScript runtime
mirror/runtime_kernels/ Rust's float functions compiled to WebAssembly for the
                     TypeScript runtime
mirror/swift/        RydshiftMirror and RydshiftApple, the Swift runtimes
mirror/swift-aborting/ the Swift runtime of a program that aborts on a panic
rydshift_island/     the Rust every island is compiled with
rydshift/            the platforms for translated Rust: rydshift::web and
                     rydshift::apple, much of them generated
tooling/cli/         the conformance runner, verify, the native fixture probe and
                     the generators written in Rust
tooling/             beside it, the generators of the platforms' bindings
tooling/fixtures/    the fixture packages, each behavior on its own, and fail/ for
                     rejected programs
tooling/testground/  the parity suite, and projects built as a user's would be: a page
                     in three browser engines, and Apple apps driven by XCUITest
tooling/oracles/     Rust's own standard library and libm, which the runtimes are held to
tooling/island_probe/ a crate with islands written by hand, for testing island hosts
docs/                whitepaper and design notes
```

## License

MIT
