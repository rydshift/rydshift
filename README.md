# rydshift

A Rust-to-TypeScript/JavaScript transpiler that leverages the Rust compiler's type system for accurate, idiomatic output.

## Overview

rydshift transpiles Rust code to TypeScript or JavaScript while preserving type information, handling complex patterns like enums, traits, and generics. Unlike simple source-to-source translators, rydshift uses `rustdoc JSON` and `cargo expand` to access the full type system, including resolved generics, trait implementations, and macro expansions.

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                            cargo rydshift                                    │
│                         (cargo subcommand)                                   │
└─────────────────────────────────────────────────────────────────────────────┘
        │                       │                       │
        ▼                       ▼                       ▼
┌───────────────┐    ┌───────────────────┐    ┌──────────────────┐
│ cargo metadata │    │ cargo doc         │    │ cargo expand     │
│               │    │ --output-format   │    │                  │
│ → Dependency  │    │ json              │    │ → Macro-expanded │
│   graph       │    │                   │    │   source code    │
│               │    │ → Full type       │    │                  │
│               │    │   registry        │    │                  │
└───────────────┘    └───────────────────┘    └──────────────────┘
        │                       │                       │
        └───────────────────────┼───────────────────────┘
                                ▼
              ┌─────────────────────────────────┐
              │         Type Registry           │
              │  • All types from all deps      │
              │  • Method signatures            │
              │  • Trait implementations        │
              │  • Generic bounds               │
              │  • User annotations             │
              └─────────────────────────────────┘
                                │
                                ▼
              ┌─────────────────────────────────┐
              │       Semantic Analyzer         │
              │  • Symbol resolution            │
              │  • Type inference               │
              │  • Trait method resolution      │
              └─────────────────────────────────┘
                                │
                                ▼
              ┌─────────────────────────────────┐
              │         Code Generator          │
              │  • TypeScript with types        │
              │  • JavaScript with JSDoc        │
              │  • WASM bindings                │
              └─────────────────────────────────┘
```

## Dependency Handling

rydshift can handle external crate dependencies in three ways, configurable per-dependency:

### Configuration

```toml
# rydshift.toml
[package]
name = "my-app"
output = "typescript"  # or "javascript"

[dependencies]
# Transpile the crate to JS/TS (full source transformation)
nalgebra = { mode = "transpile" }

# Compile to WASM and generate bindings (for performance-critical code)
image = { mode = "wasm" }

# Generate type stubs only (user provides JS implementation)
serde_json = { mode = "stub" }
```

### Modes

| Mode | Output | Use Case |
|------|--------|----------|
| `transpile` | Full JS/TS code | Pure Rust crates, algorithms, data structures |
| `wasm` | .wasm + JS bindings | Performance-critical, unsafe, or complex crates |
| `stub` | .d.ts type definitions | When a JS equivalent exists (e.g., serde_json → JSON.parse) |

### Output Structure

Transpiled dependencies are placed in a `rydshift_modules/` folder (similar to `node_modules/`):

```
dist/
├── index.ts                        # Your crate's entry point
├── lib/                            # Your crate's modules
│   ├── math.ts
│   └── utils.ts
│
├── rydshift_modules/               # Transpiled dependencies
│   ├── nalgebra/
│   │   ├── index.ts
│   │   ├── vector.ts
│   │   └── matrix.ts
│   │
│   ├── serde/
│   │   └── index.d.ts              # Stub mode: types only
│   │
│   └── @wasm/                      # WASM dependencies
│       ├── image/
│       │   ├── image.wasm
│       │   ├── image.js            # Generated bindings
│       │   └── image.d.ts          # TypeScript definitions
│       └── regex/
│           ├── regex.wasm
│           └── regex.js
│
└── package.json                    # Generated with dependencies
```

Imports in the transpiled code reference these modules:

```typescript
// In dist/index.ts
import { Vector3, Matrix4 } from "./rydshift_modules/nalgebra";
import { processImage } from "./rydshift_modules/@wasm/image";
import type { Serializer } from "./rydshift_modules/serde";
```

This structure:
- Keeps your code separate from dependencies
- Works with standard bundlers (Vite, webpack, esbuild)
- Makes it easy to inspect transpiled dependency code
- Provides a clear home for WASM binaries

## User Annotations

Use proc macro attributes to control transpilation behavior:

```rust
use rydshift::prelude::*;

#[rydshift::constructor]
pub fn new(x: i32, y: i32) -> Self {
    Self { x, y }
}

#[rydshift::rename("createElement")]
pub fn create_element(&self) -> Element {
    // Output will use createElement instead of createElement
}

#[rydshift::skip]
pub fn rust_only(&self) {
    // This method won't appear in JS/TS output
}

#[rydshift::wasm]
pub fn heavy_computation(&self, data: &[f64]) -> Vec<f64> {
    // Keep as WASM, generate bindings
}

#[rydshift::js_equivalent("Math.sqrt")]
pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}
```

## Type System Mapping

### Primitives

| Rust | TypeScript | JavaScript |
|------|------------|------------|
| `bool` | `boolean` | `boolean` |
| `i8, i16, i32, u8, u16, u32, f32, f64` | `number` | `number` |
| `i64, u64, i128, u128` | `bigint` | `bigint` |
| `char, &str, String` | `string` | `string` |
| `()` | `void` | `undefined` |

### Collections

| Rust | TypeScript/JavaScript |
|------|----------------------|
| `Vec<T>` | `Vec<T>` (from @mirror/typescript) |
| `HashMap<K, V>` | `HashMap<K, V>` |
| `HashSet<T>` | `HashSet<T>` |
| `Option<T>` | `T \| null` |
| `Result<T, E>` | `{ ok: true, value: T } \| { ok: false, error: E }` |

### Enums

```rust
// Rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}
```

```typescript
// TypeScript
type Message =
    | { tag: "Quit" }
    | { tag: "Move", x: number, y: number }
    | { tag: "Write", 0: string };
```

### Traits

Traits are transpiled to TypeScript interfaces. Implementations become namespace methods:

```rust
// Rust
trait Summarize {
    fn summary(&self) -> String;
}

impl Summarize for Article {
    fn summary(&self) -> String {
        format!("{}: {}", self.title, self.preview)
    }
}
```

```typescript
// TypeScript
interface Summarize {
    summary(): string;
}

namespace Article {
    export function summary(self: Article): string {
        return `${self.title}: ${self.preview}`;
    }
}
```

## Usage

### As a Cargo Subcommand

```bash
# Install
cargo install cargo-rydshift

# Transpile current project
cargo rydshift

# Transpile to JavaScript instead of TypeScript
cargo rydshift --js

# Transpile specific crate in workspace
cargo rydshift -p my-crate

# Output to specific directory
cargo rydshift --out-dir ./dist
```

### As a Library

```rust
use rydshift::{Transpiler, Config};

let config = Config::builder()
    .output_format(OutputFormat::TypeScript)
    .dependency_mode("nalgebra", DependencyMode::Transpile)
    .build();

let transpiler = Transpiler::new(config)?;
let output = transpiler.transpile_crate("./my-crate")?;
```

### Standalone CLI (Single File)

```bash
# For quick single-file transpilation (no dependency resolution)
rydshift input.rs output.ts
rydshift --no-expand input.rs output.js
```

## Project Structure

```
rydshift/
├── cargo-rydshift/          # Cargo subcommand (main entry point)
│   └── src/
│       ├── main.rs          # CLI parsing, orchestration
│       ├── metadata.rs      # cargo metadata parsing
│       ├── rustdoc.rs       # rustdoc JSON parsing
│       └── registry.rs      # Type registry from rustdoc
│
├── rydshift/                 # Core transpiler library
│   └── src/
│       ├── semantic/        # Semantic analysis
│       │   ├── mod.rs       # Symbol table, scopes
│       │   ├── types.rs     # ResolvedType definitions
│       │   └── analyze/     # Expression/statement analysis
│       ├── codegen/         # Code generation
│       │   ├── typescript/  # TypeScript output
│       │   └── javascript/  # JavaScript + JSDoc output
│       └── expand/          # cargo expand integration
│
├── rydshift_derive/          # Proc macro annotations
│   └── src/
│       └── lib.rs           # #[constructor], #[skip], etc.
│
├── mirror/                   # Runtime library
│   ├── rust/                # Rust stubs for JS APIs
│   └── typescript/          # @mirror/typescript npm package
│
└── tooling/                 # Test runner, scripts, and parity testing infrastructure
```

## Runtime Library (@mirror/typescript)

The transpiled code depends on `@mirror/typescript` for Rust standard library equivalents:

```bash
npm install @mirror/typescript
```

Provides:
- `Vec<T>`, `HashMap<K,V>`, `HashSet<T>`, `VecDeque<T>`
- `Option<T>`, `Result<T,E>` utilities
- `Clone`, `Debug`, `Display` trait helpers
- `Ordering` enum for comparisons

## Roadmap

- [x] Basic transpilation (functions, structs, enums)
- [x] Pattern matching and destructuring
- [x] Trait definitions and implementations
- [x] Macro expansion via `cargo expand`
- [ ] Rustdoc JSON type registry
- [ ] Cargo subcommand (`cargo rydshift`)
- [ ] User annotation proc macros
- [ ] WASM mode for dependencies
- [ ] Stub mode with JS mapping
- [ ] Async/await transpilation
- [ ] Workspace support

## License

MIT
