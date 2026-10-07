# Rydshift: Configurable Rust-to-TypeScript Translation

## Abstract

Rydshift translates Rust source into readable TypeScript or JavaScript. Rust and
JavaScript disagree on fundamentals: integers have widths and overflow rules in
Rust and do not exist in JavaScript, Rust values are copied and moved while
JavaScript objects are shared by reference, and trait dispatch has no direct
JavaScript counterpart. Any translator has to decide how each of these concepts
crosses the gap. Rydshift's position is that those decisions belong to the user:
every point where Rust semantics and JavaScript semantics diverge is a named
translation decision with a set of strategies, a documented default, and a stated
effect on behavioral parity. Constructs that no configured strategy can translate
are rejected with a diagnostic, never approximated silently.

This document describes the design. Section 8 records what is implemented today;
everything else is the direction the implementation is heading.

## 1. Motivation

Teams that run Rust on the server and TypeScript in the browser end up writing the
same logic twice: validation rules, pricing and tax calculations, state machines,
permission checks, formatting. The two copies drift. Two existing answers each give
something up:

- **WebAssembly** preserves Rust semantics exactly, but the output is an opaque
  binary. Interop with JavaScript values crosses a serialization boundary, bundles
  grow, and the code cannot be read, stepped through or tree-shaken like the rest
  of the frontend.
- **Hand-written ports** are readable but unverified, and every change must be
  made twice.

Rydshift aims for the middle: output a TypeScript developer can read, debug and
import like any other module, whose behavior is checked against the original Rust.

## 2. Design principles

1. **Parity is the contract.** For a supported construct, the generated code must
   produce the same observable results as the Rust source. Where a translation
   decision trades parity for idiom or speed, that trade is explicit, named and
   chosen by the user.
2. **Every translation decision is configurable.** A decision is resolved from, in
   order of precedence: an attribute on the item, the configuration for its module,
   the project's `rydshift.toml`, and the decision's built-in default.
3. **Correctness is not a decision.** Configurability covers representation and
   trade-offs, not whether the output is right. Control flow, pattern matching and
   name resolution have exactly one correct lowering and are not configurable.
4. **Unsupported means rejected.** When no strategy for a decision can translate a
   construct, compilation fails with a diagnostic that names the construct, the
   decision and the strategies that would handle it. Emitting `undefined` or an
   untyped fallback is a bug.
5. **Readable output.** Generated code uses plain TypeScript data (interfaces,
   discriminated unions, functions) and a small typed runtime library,
   `@rydshift/mirror`, only where the language has no equivalent.
6. **Verified by differential testing.** Every fixture runs under `rustc` and under
   a JavaScript runtime, and the results are compared. A decision's strategies are
   each tested, not only its default.

## 3. Architecture

```
Rust source
    │
    ├── cargo expand (optional)      macro expansion
    ▼
syn AST
    │
    ▼
Semantic analysis                  scopes, name resolution, type inference,
    │   ◄── stdlib registry         patterns; std/core types from rustdoc JSON
    ▼
Resolved IR
    │
    ▼
Lowering  (planned)                 translation decisions applied here
    │
    ▼
swc AST ── emitter ──► TypeScript with types, or JavaScript with JSDoc
                          │
                          └── imports @rydshift/mirror where needed
```

- **Parsing and expansion.** Source is parsed with `syn`. When `cargo expand` is
  available, macros (including derives) are expanded first so analysis sees the
  code the Rust compiler sees.
- **Semantic analysis** builds scopes and a symbol table, resolves names and
  paths, infers types and analyzes patterns, producing a resolved IR.
- **The standard library registry** supplies types, methods and trait
  implementations for `core` and `std`. It is built from the rustdoc JSON of the
  pinned nightly toolchain (`rust-toolchain.toml`) and cached in an embedded
  SurrealKV database.
- **Lowering** is the planned stage between the resolved IR and code generation.
  It is where translation decisions are applied and where expression-oriented Rust
  (blocks, `match`, `loop` and `?` as values) becomes statement-oriented
  JavaScript without changing control flow.
- **Code generation** builds an swc AST and emits TypeScript with type
  annotations, or JavaScript with JSDoc.

## 4. Translation decisions

A translation decision is a question the compiler must answer to translate some
Rust concept, together with a closed set of strategies that answer it. Each
decision specifies:

- **Scope:** which Rust constructs it governs.
- **Strategies:** the available answers, each with its parity guarantee
  (exact, or a documented divergence) and its runtime cost.
- **Default:** chosen for parity first, idiom second.
- **Rejection rule:** what is refused when the chosen strategy cannot express a
  construct, for example `Option<Option<T>>` under a nullable representation.

### 4.1 Configuration

Decisions are set project-wide in `rydshift.toml` and narrowed per module:

```toml
[translation]
integers = "wrapping"
option = "nullable"
result = "tagged"

[translation.modules."crate::money"]
integers = "bigint"
```

and per item with an attribute:

```rust
#[rydshift::translate(result = "throw")]
pub fn parse_config(input: &str) -> Result<Config, ParseError> { ... }
```

The diagnostics report lists every non-default decision in effect and where it
applied, so the configuration of any generated file can be audited.

### 4.2 Resolution

For each construct, the compiler resolves the decision from the innermost scope
outwards: item attribute, then enclosing modules from innermost to crate root, then
`[translation]`, then the default. A value that is not a known strategy for that
decision is a configuration error.

## 5. Decision catalog

"Current" describes what the compiler does today. Where current behavior is a
defect rather than a strategy, the tracking issue is linked.

### 5.1 Integers and floats

- **Scope:** `i8`..`i128`, `u8`..`u128`, `isize`, `usize`, `f32`, `f64`;
  arithmetic, division, shifts, casts, overflow.
- **Strategies:**
  - `wrapping`: `number` for widths up to 32 bits, with results masked to the
    width (`| 0`, `>>> 0`, `Math.imul`), truncating integer division and logical
    shifts for unsigned types. Exact for release-mode Rust.
  - `checked`: as `wrapping`, but overflow panics. Exact for debug-mode Rust.
  - `bigint`: `bigint` for every integer. Exact, and slower.
  - `number-unchecked`: plain `number`. Divergent on overflow, division and
    shifts; for code known not to rely on them.
- **Related:** 64 and 128 bit integers default to `bigint` under every strategy
  except `number-unchecked`. `f32` is `fround` (exact) or `f64` (divergent).
- **Current:** all widths up to 32 bits and floats are `number` with no masking,
  `/` is floating point, and casts are no-ops. See #7.

### 5.2 Option

- **Strategies:**
  - `nullable`: `T | null`. Idiomatic. Rejects `Option<Option<T>>`,
    `Option<()>` and `Option<T>` where `T` may itself be `null`.
  - `tagged`: `{ tag: "Some", value: T } | { tag: "None" }`. Exact for every `T`.
  - `class`: the `Some` and `None` classes from `@rydshift/mirror`, with Rust's
    combinator methods.
- **Current:** `nullable`, without the rejection rule, and combinators are not
  lowered. See #9.

### 5.3 Result

- **Strategies:**
  - `tagged`: `{ ok: true, value: T } | { ok: false, error: E }`.
  - `class`: `Ok` and `Err` from `@rydshift/mirror`.
  - `throw`: functions return `T` and `Err(e)` becomes a thrown error carrying
    `e`; `?` becomes ordinary propagation. Idiomatic, and only valid where every
    caller handles the error by propagating or matching.
- **Current:** `tagged` for construction and for `let x = expr?;`; other uses of
  `?` are incorrect. See #3 and #9.

### 5.4 Value semantics

- **Scope:** `Copy` and `Clone` types, assignment and argument passing of structs,
  `&mut` to scalars, `mem::swap` and `mem::take`, string mutation.
- **Strategies:**
  - `copy-on-move`: `Copy` structs are copied on assignment and when passed by
    value, so later mutation cannot alias. Exact.
  - `freeze`: values are shared and frozen; mutation of a shared value is rejected
    at compile time. Exact where accepted.
  - For `&mut` scalars: `ref-box` (a `{ value }` cell) or `return-values` (the
    function returns the updated values and the caller reassigns).
- **Current:** no value semantics; structs alias and `&mut` scalars do not work.
  See #8.

### 5.5 Equality and ordering

- **Strategies:** `structural` (a generated or runtime equality for types that
  derive `PartialEq`, and comparison for `PartialOrd`) or `reference` (`===`,
  divergent for structs, tuples and collections).
- **Current:** `===` everywhere. See #8.

### 5.6 Strings

- **Scope:** `len`, byte indexing and slicing, `chars`, comparisons.
- **Strategies:**
  - `utf8`: lengths and indices in UTF-8 bytes, `chars` by code point. Exact.
  - `utf16`: native JavaScript string semantics. Fast, and divergent for any
    non-ASCII text.
- **Current:** `utf16`, with `chars` splitting surrogate pairs. See #14.

### 5.7 Panics and bounds

- **Strategies:** panics throw a `RustPanic` error (`throw`), or terminate the
  process or worker (`abort`). Indexing, `unwrap` and `expect` are `checked`
  (bounds and presence tested, as in Rust) or `unchecked`.
- **Current:** partial; out-of-bounds indexing yields `undefined`.

### 5.8 Structs, impls and enums

- **Structs and impls:** `interface-namespace` (a data interface plus a namespace
  of functions taking `self`) or `class`.
- **Data-carrying enums:** a discriminated union whose tag field name is
  configurable, or a class hierarchy.
- **Fieldless enums:** string literal unions, TypeScript `enum`, or a frozen
  constant object.
- **Current:** `interface-namespace` and a union tagged by `tag`.

### 5.9 Traits and generics

- **Strategies:**
  - `namespaced`: each impl's methods live under the trait name
    (`Point.Display.fmt`), and generic code receives an implementation record for
    each bound.
  - `prototype`: with `class` structs, trait methods become class methods.
- `dyn Trait` and `impl Trait` resolve to the trait's interface type under both.
- **Current:** generic bounds introduce a hidden implementation parameter that
  callers never pass, and impls of different traits collide. See #21.

### 5.10 Naming

- **Strategies:** `camel` (Rust names converted to JavaScript conventions) or
  `preserve`. Under both, a name that collides after conversion, or with a
  reserved word, is a compile error rather than a silent rename.
- **Current:** `camel`, applied inconsistently between declarations and uses. See
  #5 and #12.

### 5.11 Collections and iterators

- **Collections:** `native` (`Array`, `Map`, `Set`) or `runtime` (the
  `@rydshift/mirror` `Vec`, `HashMap` and `HashSet`, which carry Rust's API).
- **Iterators:** `lazy` (generator based, matching Rust's evaluation order) or
  `eager` (array methods, faster, divergent when adapters have side effects or the
  source is infinite).
- **Current:** a mix, chosen per method name without the receiver type. See #14.

### 5.12 Modules and output layout

- **Strategies:** one ES module per Rust module with relative imports, or a single
  output file with namespaces. The import extension style (`.ts`, `.js` or none)
  and the runtime library specifier are configurable.
- **Current:** single file per input; `--project` mode writes one file per module
  but does not resolve cross-module references. See #15.

### 5.13 Formatting

- **Scope:** `format!`, `println!`, `write!`, `Display` and `Debug`.
- **Strategies:** `exact` (the runtime implements Rust's format specification,
  including width, precision, alignment, `{:?}` and `{:#?}`) or `template`
  (template literals for plain `{}`, rejecting format specs).
- **Current:** template literals, with format specs ignored. See #13.

### 5.14 Async and concurrency

- `async fn` and `.await` translate to `Promise` and `await`.
- Threads and data parallelism translate to a worker pool; the design for Rayon
  is in [multithreading.md](multithreading.md).
- **Current:** `async` is honored for free functions only. Concurrency is not
  implemented.

### 5.15 Dependencies

- Each dependency crate is `transpile` (translated like the user's crate), `wasm`
  (compiled to WebAssembly with generated bindings), or `stub` (type declarations
  only, the implementation supplied in JavaScript).
- **Current:** not implemented.

## 6. Verification

Parity is established by differential testing:

1. Each fixture in `rydshift/src/lib` is compiled by `rustc` and by Rydshift.
2. The generated code is formatted, linted and type-checked.
3. Test functions run under both, and their outputs are compared.
4. For every decision, the fixture set is run under each strategy. Divergent
   strategies are checked against their documented divergence rather than exact
   equality.

Today the runner performs steps 1 and 2; the behavioral comparison does not run.
See #19.

## 7. Non-goals

- `unsafe` code, raw pointers and FFI. These are candidates for the `wasm`
  dependency mode, not for translation.
- Lifetimes in the output. They are checked by `rustc` and erased.
- Complete coverage of `std`. Coverage grows from what real code uses, and
  anything uncovered is rejected.

## 8. Status

Implemented:

- Parsing with `syn` and optional macro expansion through `cargo expand`.
- Semantic analysis: scopes, name resolution, type inference, prelude variants
  (`Some`, `None`, `Ok`, `Err`), pattern analysis for `match`, `if let` and `for`.
- The standard library registry built from the pinned toolchain's rustdoc JSON
  (format v61) and cached in SurrealKV.
- TypeScript and JavaScript code generation through swc: functions, structs,
  impls, enums, traits, closures, `match`, `if let`, string templates.
- `rydshift.toml` for reports, macro expansion and diagnostics.
- A fixture test runner: 21 of 27 fixtures compile, format and lint cleanly.

Not yet implemented: the lowering stage, the `[translation]` configuration and
every decision in section 5 beyond its current behavior, attributes, dependency
modes and the behavioral parity harness. Defects are tracked in the issue tracker.

Roadmap, in order:

1. **Correctness foundation.** The lowering stage for control flow and `?`
   (#2, #3); reject instead of emitting `undefined` (#10); fail the build on
   errors (#11); the behavioral parity harness (#19).
2. **The decision framework.** `[translation]` configuration, module and item
   overrides, and the audit report; then the first decisions: integers (5.1),
   Option and Result (5.2, 5.3) and naming (5.10).
3. **Breadth.** Value semantics, traits and generics, modules, collections,
   strings and formatting.
4. **Tooling.** A `cargo rydshift` subcommand, dependency modes and attributes.
