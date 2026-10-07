# rydshift

A Rust-to-TypeScript and JavaScript transpiler. rydshift parses Rust, resolves it
with a semantic analyzer backed by the standard library's rustdoc JSON, and emits
TypeScript with types or JavaScript with JSDoc.

The goal is behavioral parity with the Rust source, with every point where Rust
and JavaScript semantics diverge exposed as a configurable translation decision.
The design, the decision catalog and the roadmap are in
[docs/whitepaper.md](docs/whitepaper.md).

> **Status: early and experimental.** Many constructs translate incorrectly today.
> The open issues track each known gap, and the whitepaper's status section
> summarizes what is implemented.

## Example

```rust
pub struct Rect {
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}

pub enum Shape {
    Circle(f64),
    Square(f64),
}

pub fn describe(shape: Shape) -> String {
    match shape {
        Shape::Circle(radius) => format!("circle r={}", radius),
        Shape::Square(side) => format!("square s={}", side),
    }
}

pub fn parse_width(input: &str) -> Result<f64, String> {
    let width = input.parse::<f64>().map_err(|_| "not a number".to_string())?;
    Ok(width)
}
```

compiles to:

```typescript
import { Result, match } from "@rydshift/mirror";
export interface Rect {
    width: number;
    height: number;
}
export namespace Rect {
    export function area(self: Rect): number {
        return self.width * self.height;
    }
}
export type Shape = {
    readonly tag: "Circle";
    0: number;
} | {
    readonly tag: "Square";
    0: number;
};
export function describe(shape: Shape): string {
    return match(shape, {
        Circle: ({ 0: radius })=>`circle r=${radius}`,
        Square: ({ 0: side })=>`square s=${side}`
    });
}
export function parseWidth(input: string): {
    readonly ok: true;
    value: number;
} | {
    readonly ok: false;
    error: string;
} {
    const width = Number(input);
    if (Number.isNaN(width)) return {
        ok: false,
        error: "not a number"
    } as const;
    return {
        ok: true,
        value: width
    } as const;
}
```

This output also shows two open defects: the unused `Result` import (#9), and
`Number(input)`, which accepts inputs such as `""` that Rust's `parse` rejects (#3).

## What works today

- **Items:** functions, structs with named fields, enums with unit, tuple and struct
  variants, `impl` blocks (as a namespace of functions taking `self`), traits (as
  interfaces), constants, type aliases.
- **Expressions:** arithmetic and logic, closures, method calls resolved against
  the standard library, `format!` family macros (as template literals), `vec!`.
- **Pattern matching:** `match`, `if let`, destructuring in `let` and `for`.
- **Types:** primitives, `Option<T>` as `T | null`, `Result<T, E>` as a tagged
  object, generics on functions and types, references erased.
- **Standard library knowledge:** types, methods and trait implementations of
  `core` and `std`, read from the rustdoc JSON of the pinned toolchain.
- **Macro expansion** through `cargo expand`, so derives and declarative macros
  are analyzed as the Rust compiler sees them.
- **Output:** TypeScript with type annotations, or JavaScript with JSDoc.

Known gaps are tracked as issues. The most significant: loops, blocks and `match`
in expression position are lowered to IIFEs, which breaks `return`, `break` and
`continue` inside them (#2); all integer types collapse to `number` without
overflow or integer division (#7); structs are shared by reference rather than
copied (#8); and unsupported constructs can be emitted as `undefined` instead of
failing (#10).

## Requirements

- [rustup](https://rustup.rs). `rust-toolchain.toml` pins the nightly toolchain
  with its `rust-docs-json`, `clippy` and `rustfmt` components, and rustup installs
  them on the first build.
- [cargo-expand](https://github.com/dtolnay/cargo-expand) (optional) for macro
  expansion: `cargo install cargo-expand`. Without it, sources are analyzed
  unexpanded.
- [pixi](https://pixi.sh) to run the project's tasks.
- [Biome](https://biomejs.dev) for the test runner's format and lint checks.

## Usage

Build:

```bash
pixi run build
```

Compile a single file. The output format follows the output extension:

```bash
./target/debug/rydshift input.rs output.ts   # TypeScript with types
./target/debug/rydshift input.rs output.js   # JavaScript with JSDoc
```

Options:

| Option | Effect |
|---|---|
| `--expand` / `--no-expand` | Force macro expansion on or off |
| `--features <F,...>` | Features passed to `cargo expand` |
| `--manifest-path <PATH>` | Cargo.toml to expand against, instead of discovering it |
| `--project <DIR>` | Compile every module of a crate, one output file per module. Cross-module references are not resolved yet (#15) |

Set `RYDSHIFT_TRACE=1` to print per-phase timings.

### Standard library registry

Standard library types come from `core.json` and `std.json` in the pinned
toolchain's `rust-docs-json` component. The build records that directory in the
binary, and `RYDSHIFT_RUSTDOC_JSON_DIR` overrides it at runtime. The first run
builds a cache in an embedded SurrealKV database under the user cache directory
(`~/Library/Caches/rydshift/db` on macOS). The cache rebuilds automatically when
the toolchain pin changes.

### Configuration

`rydshift.toml` is discovered from the input file's directory (or the `--project`
directory) upwards. Unknown keys are an error, and relative paths resolve against
the file's directory.

```toml
[expansion]
enabled = true              # command-line flags override these values
features = ["serde"]
release = false
manifest_path = "Cargo.toml"

[report]                    # --project mode only
enabled = true
path = "reports/rydshift-report.md"

[diagnostics]               # --project mode only
warnings_as_errors = false
```

Translation decisions (the `[translation]` table described in the whitepaper) are
not implemented yet.

## Runtime library

Generated code imports helpers such as `match` from `@rydshift/mirror`, the
TypeScript package in `mirror/typescript`. It is not published yet, and its
`Option` and `Result` classes do not yet match the representation the compiler
emits (#18).

## Testing

```bash
pixi run test          # compile every fixture to TypeScript, then check the output
pixi run test:js       # the same for JavaScript, then the behavioral suite
pixi run test:verbose
cargo test --workspace # unit tests, including the registry against the real rustdoc JSON
```

The runner compiles each fixture in `rydshift/src/lib/` into
`rydshift/outputs/{typescript,javascript}/`, formats it with Biome, type-checks it
with `tsc --strict` and lints it with Biome, and reports failures. Currently 2 of 27
fixtures pass in TypeScript mode and none in JavaScript mode. The behavioral suite
runs only once every fixture compiles, and the comparison against `rustc` does not
run yet (#19).

## Project structure

```
rydshift/            core compiler
  src/config/        rydshift.toml
  src/expand/        cargo expand integration
  src/semantic/      scopes, name resolution, type inference, patterns
  src/registry/      stdlib registry: rustdoc JSON parsing, SurrealKV cache
  src/codegen/       TypeScript and JavaScript backends (oxc)
  src/lib/           test fixtures
rydshift_derive/     attribute macros (not yet read by the compiler)
mirror/              runtime: rust/ declares JavaScript and web APIs, typescript/ is @rydshift/mirror
tooling/             test runner and parity test harness
playground/          SvelteKit and vanilla JavaScript demos
docs/                whitepaper and design notes
```

## License

MIT
