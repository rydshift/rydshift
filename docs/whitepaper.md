# Rydshift: Configurable Rust-to-TypeScript Translation

## Abstract

Rydshift translates Rust source into TypeScript. Rust and
JavaScript disagree on fundamentals: integers have widths and overflow rules in
Rust and do not exist in JavaScript, Rust values are copied and moved while
JavaScript objects are shared by reference, and trait dispatch has no direct
JavaScript counterpart. Any translator has to decide how each of these concepts
crosses the gap. Rydshift's position is that those decisions belong to the user:
every point where Rust semantics and JavaScript semantics diverge is a named
translation decision with a set of strategies, a documented default, and a stated
effect on behavioral parity. Constructs that no configured strategy can translate
are rejected with a diagnostic, never approximated silently.

This document describes the design. Today the compiler implements one strategy
per decision, chosen for exact parity; section 7 records what is implemented, and
everything else is the direction the implementation is heading.

## 1. Motivation

Teams that run Rust on the server and TypeScript in the browser end up writing the
same logic twice: validation rules, pricing and tax calculations, state machines,
permission checks, formatting. The two copies drift. Two existing answers each give
something up:

- **WebAssembly** preserves Rust semantics exactly, but the output is an opaque
  binary. Interop with JavaScript values crosses a serialization boundary, bundles
  grow, and the code cannot be stepped through or tree-shaken like the rest of
  the frontend.
- **Hand-written ports** drift from the original, and every change must be made
  twice.

Rydshift aims for the middle: output a TypeScript developer can import, step
through and tree-shake like any other module, with the behavior of the original
Rust.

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
5. **Plain JavaScript data.** Generated code uses plain TypeScript data (interfaces,
   discriminated unions, functions) and a small typed runtime library,
   `@rydshift/mirror`, only where the language has no equivalent.

## 3. Architecture

```
Rust crate
    │
    ▼
rustc (rydshift as the driver)      parsing, macro expansion, name resolution,
    │                                type checking, trait selection, borrow checking
    ▼
THIR per body                        typed, desugared, every method call resolved
    │
    ▼
Resolution                           what the Rust means: impls selected, moves and
    │                                ownership found, std items named
    ▼
Rydshift IR                          owned data, independent of rustc and of the
    │                                output language
    ▼
Back end                             expressions to statements, places, patterns,
    │                                dictionaries, drop glue; std items mapped onto
    ▼                                the runtime
oxc AST ── oxc_codegen ──► TypeScript, one module per Rust module
                               │
                               └── imports @rydshift/mirror where needed
```

- **The compiler front end is rustc.** rydshift is a rustc driver built against
  the pinned nightly's compiler crates. `rydshift build` runs `cargo check` with
  rydshift as the workspace wrapper, so the user's crate is compiled exactly as
  cargo would compile it: macros, derives, features and dependencies included.
  After analysis, rydshift reads each body's THIR (typed high-level IR), where
  every expression carries its type, every method call and operator is resolved
  to its definition, and `for`, `?`, `.await` and `format_args!` are desugared.
- **Resolution** is the only stage that reads rustc. It turns each body into the
  Rydshift IR and decides everything that depends on what the Rust means: the impl a
  call selects, what a pattern or a closure moves, what an iterator or a future owns.
  The IR names no output language, so another back end starts from the same IR.
- **The back end** turns expression-oriented Rust into statement-oriented TypeScript
  without changing control flow. Blocks, `match`, `if`, `loop` and `?` in value
  position write into a destination (a variable, a return, or nothing), loops and
  labeled blocks carry Rust's labels, and `match` becomes a chain of pattern tests.
  No immediately invoked function expressions are emitted.
- **Trait calls** are resolved with rustc's own trait selection. A call with a
  concrete receiver calls the impl directly; a call on a type parameter goes
  through a dictionary (an implementation record) that callers pass for each bound.
- **Std items** are recognized by definition path during resolution and named as
  enum variants in the IR. The back end generates each as a call onto
  `@rydshift/mirror`, or inline where JavaScript has an exact equivalent. Anything
  not recognized is an error at the call's span.
- **Code generation** builds an oxc AST and prints it with `oxc_codegen`. Output
  type-checks under TypeScript 7 with `strict`, `noUncheckedIndexedAccess` and
  `exactOptionalPropertyTypes`.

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

"Current" describes the strategy the compiler implements today.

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
- **Current:** `checked` or `wrapping` according to the crate's `overflow-checks`
  setting, so debug builds panic and release builds wrap exactly as rustc's
  output does. Widths up to 32 bits, `isize` and `usize` are `number`; 64 and 128
  bit integers are `bigint`; `f32` rounds through `Math.fround`, and a 64 or 128
  bit integer or a decimal read as one rounds once, deciding the rare `f64` that
  lands on a tie of two `f32`s by the exact value. An `isize` or `usize` value
  beyond 2^53 other than `MIN` and `MAX` cannot be held exactly by a `number` and
  panics when it arises, a checked operation included: overflow is only past the
  type's own range.
- **Float functions:** `sin`, `exp`, `ln`, `powf`, `hypot`, `mul_add` and the
  rest are a TypeScript port of Rust's own `libm`, for `f64` and `f32`. Native Rust
  calls the host's math library, so its last digit varies by platform; the
  reference here is Rust on `wasm32`, where the math is Rust's own, and the port
  matches it bit for bit. The engine's `Math` functions are not used: they differ
  from Rust in the last digit on some inputs.

### 5.2 Option

- **Strategies:**
  - `nullable`: `T | null`. Idiomatic. Rejects `Option<Option<T>>`,
    `Option<()>` and `Option<T>` where `T` may itself be `null`.
  - `tagged`: `{ tag: "Some", value: T } | { tag: "None" }`. Exact for every `T`.
  - `class`: the `Some` and `None` classes from `@rydshift/mirror`, with Rust's
    combinator methods.
- **Current:** an exact variant of `nullable`: `T | null`, where a payload that
  may itself be `null` (`Option<Option<T>>`, `Option<()>`, a type parameter) is
  boxed in a runtime `Some`. Every combinator is lowered.

### 5.3 Result

- **Strategies:**
  - `tagged`: `{ ok: true, value: T } | { ok: false, error: E }`.
  - `class`: `Ok` and `Err` from `@rydshift/mirror`.
  - `throw`: functions return `T` and `Err(e)` becomes a thrown error carrying
    `e`; `?` becomes ordinary propagation. Idiomatic, and only valid where every
    caller handles the error by propagating or matching.
- **Current:** `tagged`, with `?` lowered as an early return in every position,
  applying the `From` conversion of the error type.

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
- **Current:** `copy-on-move` for `Copy` values, and `ref-box` for `&mut` to
  numbers, strings, enums and options; `&mut` to an object is the object, and
  assignment through it replaces its contents in place. A `&mut T` to a type
  parameter is whichever of the two its holder keeps: generic code cannot know,
  so it reads and writes such a reference through the runtime. A copy reaches as
  deep as Rust's: through tuples, arrays, structs, enum variants and the payloads
  of `Option` and `Result`, and through the record of the `Copy` bound for a type
  parameter. `mem::swap`, `mem::replace` and `mem::take` are exact.
- **Constants:** every use of a `const` is a value of its own, as in Rust, so
  changing one use never changes another. A constant nothing can change in place
  (a number, a string, a fieldless enum) is one shared value; a `Copy` object is
  copied at each use; an owned value such as a `Vec` is lowered to a function and
  evaluated at each use, including each element of `[CONSTANT; n]`. A `static` is
  one place. Every constant and static is a function declaration that gives its
  value, the others computing it on first use and keeping it, because a function
  declaration exists before any code of its module runs: Rust has no order of
  loading, and a module reached through a cycle of imports finds its constants
  whole. A trait record holds an associated constant as that function. A
  `static mut`, which rustc reaches through a raw pointer, is read and written in
  place: its function gives the cell that holds it, so every module shares it.
- **Drops:** values are dropped where Rust drops them. A temporary lives until
  the end of the scope rustc assigns it (the enclosing statement, a condition, a
  match arm), so a `RefCell` borrow taken in an `if` condition is released before
  the body runs; a value nobody takes is dropped where it was produced. Generic
  code drops a value of a type parameter with the drop function its caller hands
  it for that type, and a value of an associated type with the one the bound's
  record carries.

### 5.5 Equality and ordering

- **Strategies:** `structural` (a generated or runtime equality for types that
  derive `PartialEq`, and comparison for `PartialOrd`) or `reference` (`===`,
  divergent for structs, tuples and collections).
- **Current:** `structural`, through the `PartialEq`, `PartialOrd` and `Ord`
  records of each type.

### 5.6 Strings

- **Scope:** `len`, byte indexing and slicing, `chars`, comparisons.
- **Strategies:**
  - `utf8`: lengths and indices in UTF-8 bytes, `chars` by code point. Exact.
  - `utf16`: native JavaScript string semantics. Fast, and divergent for any
    non-ASCII text.
- **Current:** `utf8`. Strings are JavaScript strings; lengths, indices and
  slicing are measured in UTF-8 bytes, slicing inside a character panics like
  Rust, and `chars` iterates code points.

### 5.7 Panics and bounds

- **Strategies:** panics throw a `RustPanic` error (`throw`), or terminate the
  process or worker (`abort`). Indexing, `unwrap` and `expect` are `checked`
  (bounds and presence checked, as in Rust) or `unchecked`.
- **Current:** `throw` and `checked`, with Rust's panic messages. A binary's
  entry module catches a panic that reaches `main`, prints it to standard error
  and exits with status 101; an `Err` returned from `main` prints as
  `Error: {err:?}` and exits with status 1.

### 5.8 Structs, impls and enums

- **Structs and impls:** `interface-namespace` (a data interface plus a namespace
  of functions taking `self`) or `class`.
- **Data-carrying enums:** a discriminated union whose tag field name is
  configurable, or a class hierarchy.
- **Fieldless enums:** string literal unions, TypeScript `enum`, or a frozen
  constant object.
- **Current:** a data type plus an object of functions taking `self`; fieldless
  enums are string literal unions, others a union tagged by `tag`.

### 5.9 Traits and generics

- **Strategies:**
  - `namespaced`: each impl's methods live under the trait name
    (`Point.Display.fmt`), and generic code receives an implementation record for
    each bound.
  - `prototype`: with `class` structs, trait methods become class methods.
- `dyn Trait` and `impl Trait` resolve to the trait's interface type under both.
- **Current:** `namespaced`. A generic function takes, after its operands, its
  const parameters, a dictionary for each bound, and one optional drop function
  for each type parameter whose values may need dropping. A generic impl's
  record is a factory taking the same for the impl, and a trait method takes
  them for the generics it declares itself. `impl Trait` is its hidden type.
  A pointer to a trait object is a fat pointer, `{ data, vtable }`, as in Rust:
  for `&dyn Trait` and `Box<dyn Trait>` the data is the concrete value, and for a
  trait object behind `Rc`, `RefCell` or a guard it is those wrappers, so
  `Rc<RefCell<T>>` coerces to `Rc<RefCell<dyn Trait>>` and keeps sharing its
  allocation. The vtable holds the trait's methods, each supertrait's record by
  name (which makes upcasting a spread), and the concrete type's drop glue.

### 5.10 Naming

- **Strategies:** `camel` (Rust names converted to JavaScript conventions) or
  `preserve`. Under both, a name that collides after conversion, or with a
  reserved word, is a compile error rather than a silent rename.
- **Current:** `camel`. Every binding is handed out from the names already in
  scope: a taken name gets a number (`value2`) and a reserved word an underscore
  (`try_`). The runtime's names are taken in every module, so a local called
  `ok` becomes `ok2`, and a runtime export is imported under a `Mirror` alias
  only when an item of the module has its name. Names the compiler makes up by
  position (`dictionary0`, `argument1`) have a shape nothing else is given.

### 5.11 Collections and iterators

- **Collections:** `native` (`Array`, `Map`, `Set`) or `runtime` (the
  `@rydshift/mirror` `Vec`, `HashMap` and `HashSet`, which carry Rust's API).
- **Iterators:** `lazy` (generator based, matching Rust's evaluation order) or
  `eager` (array methods, faster, divergent when adapters have side effects or the
  source is infinite).
- **Current:** `Vec`, arrays and slices are JavaScript arrays operated on by the
  runtime; maps and sets are runtime classes; iterators are `lazy`. A hash map or
  set iterates in the order of insertion, which is one order its random hasher
  can give; one with a hasher of its own is rejected, since its order is that
  hasher's.

### 5.12 Modules and output layout

- **Strategies:** one ES module per Rust module with relative imports, or a single
  output file with namespaces. The import extension style (`.ts`, `.js` or none)
  and the runtime library specifier are configurable.
- **Current:** one ES module per Rust module, with `.ts` relative imports and
  the runtime imported from `@rydshift/mirror`. A library crate's root is
  `index.ts`; a binary crate's is `bin/<name>.ts`, an entry module that runs
  `main`.

### 5.13 Formatting

- **Scope:** `format!`, `println!`, `write!`, `Display` and `Debug`.
- **Strategies:** `exact` (the runtime implements Rust's format specification,
  including width, precision, alignment, `{:?}` and `{:#?}`) or `template`
  (template literals for plain `{}`, rejecting format specs).
- **Current:** `exact`.

### 5.14 Async and concurrency

- `async fn` and async blocks translate to lazy futures that make progress only
  when polled, as in Rust. Bridging them to `Promise` is a strategy for code that
  awaits JavaScript APIs.
- Threads and data parallelism translate to a worker pool; the design for Rayon
  is in [multithreading.md](multithreading.md).
- **Current:** futures are generator-backed and polled by the program, so
  executors written in Rust work unchanged. `Mutex` and `RwLock` work with
  single-threaded semantics. Threads are not implemented.

### 5.15 Dependencies

- Every dependency is translated, by the same compiler and to the same standard
  as the user's crate. There is no second mode with different rules for
  third-party code.
- Widely used crates are translated ahead of time and published as packages on
  JSR. A registry records which crate versions and feature sets have a published
  translation; a dependency found there is imported from its package, and one
  that is not is translated as part of the build.
- Generic code takes dictionaries instead of being monomorphized, so one
  published translation serves every instantiation. A translation is specific to
  a crate version, a feature set and the compiler's naming and calling
  conventions, so the registry is keyed by all three.
- Procedural macros and build scripts run natively during analysis and are never
  translated.
- **Current:** not implemented. The compiler translates the selected package
  only.

### 5.16 WebAssembly

- **Scope:** Rust that JavaScript cannot express exactly: `unsafe` memory, raw
  pointers, unions, layout queries, SIMD. WebAssembly is not a way to consume a
  dependency; dependencies are translated (5.15).
- **Opt-in:** `wasm = true` in `rydshift.toml`. Without it, code that needs
  WebAssembly is rejected at its span: the Rust is too complex to compile without
  WebAssembly, and the fix is to opt in or to simplify the code or its
  dependencies.
- **Ports first:** whatever TypeScript can compute exactly is ported, even where
  WebAssembly would be faster, so that it never depends on the opt-in. Float math
  is the first case (5.1).
- **Runtime kernels:** the same parts of `@rydshift/mirror` compiled from Rust to
  WebAssembly. A build without WebAssembly uses the port; a build with it uses
  the kernel, with identical results and, for the functions where the port is
  slow, less time per call. On a build without it, the compiler notes that
  enabling WebAssembly would make the code faster. The kernel exists
  (`mirror/kernel`) and is what the port is verified against; generated code does
  not use it yet.
- **Islands:** a function the compiler cannot translate, whose signature can
  cross the boundary, is compiled by rustc and called through a generated
  TypeScript function of the same name and signature. The rest of the crate is
  translated as usual. The whole crate is compiled a second time for
  `wasm32-wasip1`, with one export written into it for each island function, so
  an island function calls whatever else the crate has as Rust does, and what
  only island code calls needs no export and may take anything.
- **What crosses:** by value. A number, a `bool` or a `char` is one value of the
  machine. Text, vectors, arrays, tuples, options, results, and the crate's
  structs and enums of plain data cross as bytes, in one little-endian form both
  sides are tested against. A shared borrow is held by the export and lent for
  the call; a mutable one is written back when the call ends, however it ends.
  A formatter crosses as its options: the island formats with a formatter of the
  same fill, alignment, sign, width and precision, and what it wrote is written
  where the formatter writes, indented as deep as pretty output is there.
- **Values that stay in the island:** a struct, an enum or a union with a raw
  pointer or a union in it has no form in TypeScript. Its values live in the
  island, boxed, and the generated code holds each by a handle: the address of
  its box. Whatever reads or builds its fields, or tells its variants apart, is
  set aside with it, so the code that only moves such a value, lends it or keeps
  it in a collection is translated. A handle crosses by itself, by reference, or
  given back in an option or a result. When the generated code lets go of one,
  the island drops the value, destructor and all. A type whose values are copied,
  or that is generic, has no handles: its values never leave the island, and the
  impls of its traits are the island's too. So are those of a type nothing
  translated has a value of.
- **Exactness:** an island is Rust on a target of its own, and is held to the
  program the crate was analysed as. A panic unwinds inside it, with every
  destructor run, and goes on through the TypeScript as the panic it is, so the
  island's standard library is built to unwind. What the island prints goes
  through the program's own output, in order. A pointer is 32 bits there:
  `usize` and `isize` do not cross, and a layout query whose answer differs
  between the two targets stops the build at the query. What is written into the
  crate moves no line of it. Float functions the island computes are Rust's own
  `libm`, which is what the runtime ports.
- **Rejection rule:** code that needs WebAssembly and whose signature cannot
  cross the boundary (it takes a closure, a trait object or a collection other
  than a vector) is rejected with or without the opt-in, unless nothing
  translated can reach it. This is the only Rust the compiler refuses outright.
- **By name:** an `[island]` table in `rydshift.toml` sets functions, methods and
  whole modules aside whatever they need, by path. A path that names nothing, or
  several things, or a thing that cannot be an island function by name is an
  error, so a renamed function cannot silently leave the island.
- **One program, one island:** a binary's island holds its library's island
  functions too, and the library takes the binary's island in place of its own,
  so a program has one copy of each static, as it does natively. What only island
  code uses is compiled into the island and never translated; a static that
  holds state and that both sides reach is rejected.
- **Current:** islands are built by `rydshift build` for a library and its
  binaries, and by `rydshift compile` for a file: functions of modules and
  methods of impls, the methods of a standard derive among them, with every kind
  of value above and values that stay in the island, formatted by their own
  `Debug` and `Display`, and items set aside by name. Not yet: runtime kernels in
  generated code.

### 5.17 Callers outside the translated code

- **Scope:** values that reach generated code from hand-written JavaScript or
  TypeScript. Rust checks argument types at compile time; TypeScript's `number`,
  `string` and `boolean` are wider than `i32`, `u8`, `f32` or `char`, so a caller
  can pass a value no Rust program could.
- **Rule:** a value is checked once, where it enters. A function reachable from
  outside the crate checks each scalar argument (integers, floats, `bool`,
  `char`, strings) on entry and throws a `TypeError` naming the type and the
  value. Past the entry nothing re-checks, so translated code calling translated
  code pays nothing more than the entry check itself.
- **Current:** scalar parameters are checked, directly or behind a shared
  reference. Aggregates built by the caller (an object passed where a struct is
  expected, an array for a `Vec`) are not, and neither is a field the caller
  assigns to an object the translated code owns.
- **Known gap:** the check follows Rust's visibility, but the generated modules
  export more than that. Every function is exported so that other generated
  modules can import it, and the methods of trait impls sit in exported records.
  A caller that imports a crate-private function or calls a record method
  directly reaches code that checks nothing. Closing it means exporting only what
  Rust exposes plus what another module actually imports, and checking exactly
  the first set.

## 6. Non-goals

- Translating `unsafe` code, raw pointers and FFI to JavaScript. They have no
  exact JavaScript form; they are candidates for WebAssembly modules called from
  the generated code.
- Lifetimes in the output. They are checked by `rustc` and erased.
- Complete coverage of `std`. Coverage grows from what real code uses, and
  anything uncovered is rejected.

## 7. Status

Implemented:

- The rustc driver: `rydshift build` for library and binary crates through
  cargo, `rydshift compile` for single files, and errors reported at their spans.
- Lowering of the whole expression language: control flow with labels and
  values, `?`, patterns including slices, bindings by reference and nested
  options, closures with Rust's capture semantics, const generics, async blocks
  and functions, hand-written `Future` impls and executors, drop glue for `Drop`,
  `Rc`, `Arc`, guards and trait objects, and temporaries with Rust's lifetimes.
- Traits and generics through dictionaries, associated types and constants,
  default methods, operator traits and generic impls; trait objects with
  supertrait dispatch, upcasting and shared pointers.
- The strategies under "Current" in section 5, one per decision.
- `@rydshift/mirror`: integers and floats, strings, `Option` and `Result`,
  formatting, `Vec` and slices, `VecDeque`, `HashMap`, `HashSet`, `BTreeMap`,
  `BTreeSet`, `BinaryHeap`, iterators, `Cell`, `RefCell`, `Rc`, `Weak`, `Mutex`,
  `RwLock`, futures, `Duration`, `Instant` and `SystemTime`.

Not yet implemented: the `[translation]` configuration and every strategy in
section 5 other than the current one, attributes, dependencies, WebAssembly,
threads, and
the parts of `std` that real code has not needed yet.

Roadmap, in order:

1. **Breadth.** Grow `std` coverage from real crates.
2. **The decision framework.** `[translation]` configuration, module and item
   overrides, and the audit report; then alternative strategies for integers,
   Option and Result, and naming.
3. **Performance.** Inline JavaScript arithmetic where the types prove it exact.
4. **Tooling.** A `cargo rydshift` subcommand, translated dependencies with the
   package registry, and attributes.
