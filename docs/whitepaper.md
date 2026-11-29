# Rydshift: Configurable Rust Translation

## Abstract

Rydshift translates Rust source into other languages through back ends, each a plugin of
its driver; this document describes the driver and its TypeScript back end. Rust and
JavaScript disagree on fundamentals: integers have widths and overflow rules in
Rust and do not exist in JavaScript, Rust values are copied and moved while
JavaScript objects are shared by reference, and trait dispatch has no direct
JavaScript counterpart. Any translator has to decide how each of these concepts
crosses the gap. Rydshift's position is that those decisions belong to the user:
every point where Rust semantics and JavaScript semantics diverge is a named
translation decision with a set of strategies, a documented default, and a stated
effect on behavioral parity. Constructs that no configured strategy can translate
are rejected with a diagnostic, never approximated silently.

This document describes the design: what each decision is, the strategies it can
take, and what each costs in parity.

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
  rydshift as the rustc wrapper, so the user's crate and every crate it depends on
  are compiled exactly as cargo would compile them: macros, derives and features
  included.
  After analysis, rydshift reads each body's THIR (typed high-level IR), where
  every expression carries its type, every method call and operator is resolved
  to its definition, and `for`, `?`, `.await` and `format_args!` are desugared.
- **Resolution** is the only stage that reads rustc. It turns each body into the
  Rydshift IR and decides everything that depends on what the Rust means: the impl a
  call selects, what a pattern or a closure moves, what an iterator or a future owns.
  The IR names no output language, so another back end starts from the same IR.
- **A back end is a plugin.** The driver runs it as a process of its own and hands it the
  IR of each crate as JSON; it answers with the files it generated and what it reports at
  the spans the IR carries. It says what its language expresses, how it hosts what it
  does not, and the decisions of how its output is written, which the driver reads from
  every scope beside its own. A build names its back end. What follows is the TypeScript
  back end, the one in the repository.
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
  construct, for example a format spec under `formatting = "template"`.

A construct with one exact translation and nothing to trade is no decision: how
an `Option`, a `Result`, a struct or an enum is written is fixed, and described in
the catalog with the decisions.

Some decisions are Rust's semantics, and the driver owns them whatever the output
language: what an integer that overflows does (`integers`), whether indexing and
unwrapping check (`bounds`), and what a panic does (`panics`). The rest are how a back
end writes its output, and each back end declares its own: for TypeScript, how integers
are held (`holding`), how text is measured, how modules import one another, the runtime's
specifier, how an `f32` is computed and how formatting is written. The driver reads both
kinds from every scope alike.

### 4.1 Configuration

Decisions are set project-wide in `rydshift.toml` and narrowed per module:

```toml
[translation]
integers = "wrapping"
panics = "abort"

[translation.modules."crate::geometry"]
f32 = "f64"
```

and per item with an attribute:

```rust
#[cfg_attr(rydshift, rydshift_tool::translate(bounds = "unchecked"))]
pub fn checksum(bytes: &[u8]) -> u32 { ... }
```

The diagnostics report lists every non-default decision in effect and where it
applied, so the configuration of any generated file can be audited.

### 4.2 Resolution

For each construct, the compiler resolves the decision from the innermost scope
outwards: item attribute, then enclosing modules from innermost to crate root, then
`[translation]`, then the default. A value that is not a known strategy for that
decision is a configuration error.

## 5. Decision catalog

"Default" is the strategy a build takes where nothing configures the decision: the
one that keeps exact parity.

### 5.1 Integers and floats

- **Scope:** `i8`..`i128`, `u8`..`u128`, `isize`, `usize`, `f32`, `f64`;
  arithmetic, division, shifts, casts, overflow.
- **Strategies:**
  - `integers = "wrapping"`: `number` for widths up to 32 bits, with results masked to
    the width (`| 0`, `>>> 0`, `Math.imul`), truncating integer division and logical
    shifts for unsigned types. Exact for release-mode Rust.
  - `integers = "checked"`: as `wrapping`, but overflow panics. Exact for debug-mode Rust.
  - `integers = "unchecked"`: the operators are JavaScript's own, on the author's word that
    nothing overflows or divides by zero: `+`, `-`, `*` and `%` as they are and `/`
    truncated, on a number or a bigint as the type is held, and the bit operators and shifts
    of numbers to 32 bits (a `u32`'s read back as unsigned), those of wider numbers and of
    bigints through the runtime. Nothing wraps or checks, so it is exact wherever nothing
    overflows; `/` by zero is no panic. Any scope can set it.
  - `holding = "bigint"`: `isize` and `usize` are `bigint`s as the wider integers are, so
    every integer is exact, past 2^53 too. It decides how values are held, which every crate
    of the program shares, so it is set in `[translation]` alone. The runtime counts in
    numbers: a pointer-sized integer of a standard function's own signature crosses at each
    call, into a number and back, and one past 2^53 that reaches the runtime as a count or an
    index panics, `usize::MAX` aside, since no collection holds that many elements.
  - `holding = "number"`: every integer is a plain `number`, the 64 and 128 bit ones too,
    so a value past 2^53 is rounded; with `integers = "unchecked"`, the arithmetic of code
    that keeps below it. Like `bigint`, it is set in `[translation]` alone; `checked` and
    `wrapping` are computed by the runtime on the numbers. The runtime holds the wider
    integers as bigints, so one of a standard function's own signature crosses at each call,
    and an integer type's own methods, its parsing, formatting and hashing are exact up to
    2^53 and panic past it, each type's bounds aside.
- **Related:** 64 and 128 bit integers are `bigint`s under every holding but `number`. `f32` is `exact` (rounded through `Math.fround` after each
  operation and cast) or `f64`, for any scope: an `f32`'s arithmetic, casts and operator records
  are not rounded, so it holds the `f64` a number computes, and the runtime writes and computes
  with what it holds. Divergent wherever the rounding shows.
- **Default:** `checked` or `wrapping` according to the crate's `overflow-checks`
  setting, so debug builds panic and release builds wrap exactly as rustc's
  output does. Widths up to 32 bits are `number`; `isize` and `usize` are numbers
  while safe and canonical bigints otherwise; 64 and 128 bit integers are `bigint`;
  `f32` rounds through `Math.fround`, and a 64 or 128
  bit integer or a decimal read as one rounds once, deciding the rare `f64` that
  lands on a tie of two `f32`s by the exact value. Pointer-sized arithmetic stays
  exact across the safe-number boundary and overflows only past the type's own range.
- **Float functions:** `sin`, `exp`, `ln`, `powf`, `hypot`, `mul_add` and the
  rest are a port of Rust's own `libm`, for `f64` and `f32`, in each runtime. Native
  Rust takes them from the C library where the platform has one, whose last digit
  varies by platform and by processor, so the reference is the deterministic one:
  the math Rust brings where it brings its own, the pinned toolchain's `libm`
  (`tooling/oracles/libm`, copied by `pixi run generate:libm` and held to the toolchain's by
  a gate). Each port matches it bit for bit, and parity's native run computes with it
  too (`tooling/oracles/reference_math`, which the fixture probe links in place of the C
  library's). JavaScript's built-in `Math` functions and the platform's are not used:
  they differ from Rust's in the last digit on some inputs.

### 5.2 Option

- **Translation:** `T | null`, where a payload that may itself be `null`
  (`Option<Option<T>>`, `Option<()>`, a type parameter) is boxed in a runtime `Some`. Every
  combinator is lowered.

### 5.3 Result

- **Translation:** `{ ok: true, value: T } | { ok: false, error: E }`, with `?` lowered as an
  early return in every position, applying the `From` conversion of the error type.

### 5.4 Value semantics

- **Scope:** `Copy` and `Clone` types, assignment and argument passing of structs,
  `&mut` to scalars, `mem::swap` and `mem::take`, string mutation.
- **Translation:** `Copy` structs are copied on assignment and when passed by value,
  so later mutation cannot alias. `&mut` to a number, a string, an enum or an option is a
  `{ value }` cell; `&mut` to an object is the object, and assignment through it replaces its
  contents in place. A `&mut T` to a type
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
  record carries. A value of a type whose `Drop` impl has bounds keeps the records
  of them from where it is built, as a trait object keeps its vtable, so whatever
  drops it hands its destructor what the bounds give without knowing the type's
  arguments. The ADT type in the IR also carries its const arguments, and generated
  glue hands those to a const-generic destructor. A part moves out on its own and what is left is dropped where the
  whole would have been: a field of a struct, of `Reverse` or an end of a range,
  the payload of an option, a result or a ready `Poll`, what a box in a part
  holds, a part of a temporary, and an element of an array, whose remaining
  elements drop in the order Rust's drop elaboration gives them. Where the
  alternatives of an or-pattern move different parts, what moved is what the one
  that matched moved.
- **Closures:** a closure that takes a value, whole or a part of one, owns a
  value of its own from where it is made: a copy of a `Copy` value, or what was
  moved in. What it does to its value is not seen outside, nor what is done
  outside in it, and two closures made from one local each have their own. A
  part with a destructor is the closure's to drop, and the rest of its value
  stays with the owner, which drops only that. A closure that holds values a
  clone must copy, because it changes them or they are not `Copy`, is made by a
  function of them, and its clone calls that function again with their clones;
  any other closure's clone shares it.
- **Functions as values:** a function of the crate, or a method of one of its
  traits, is the function itself, the method of the impl its arguments select. A
  function of the standard library, or a method of one of its traits, is a
  closure that calls it with its parameters, the call resolved as any call to it
  is, so whatever cannot be called cannot be taken as a value either.

### 5.5 Equality and ordering

- **Translation:** a generated or runtime equality for types that derive `PartialEq`, and
  comparison for `PartialOrd`.
- **Default:** `structural`, through the `PartialEq`, `PartialOrd` and `Ord`
  records of each type. A record carries the methods a type overrides (`ne`, `lt`, `le`,
  `gt`, `ge`, `max`, `min`, `clamp`), and generic code and the standard library call them
  where Rust does, so a comparison with side effects runs as it does in Rust. `Rc`'s `==`
  compares by identity first when what it holds is `Eq`, as Rust specializes it. A generic
  `PartialEq` record carries whether `Eq` also holds, so this choice remains exact after
  monomorphization is erased.
  A debug record similarly carries whether an iterator has Rust's trusted random-access marker;
  generic `Zip` values therefore write either `Zip` alone or both iterators as Rust does.

### 5.6 Strings

- **Scope:** `len`, byte indexing and slicing, `chars`, comparisons.
- **Strategies:**
  - `utf8`: lengths and indices in UTF-8 bytes, `chars` by code point. Exact.
  - `utf16`: native JavaScript string semantics: every length and offset, of a search, a
    slice, a boundary or what a `String` is changed at, is in the UTF-16 code units a
    JavaScript string is made of, and a boundary inside a character of two units is none.
    Fast, and divergent for any non-ASCII text. The runtime is the program's, so `strings` is
    set in `[translation]` alone, and every module tells the runtime when it measures in
    units. `char::len_utf8` and `as_bytes` stay in UTF-8.
- **Default:** `utf8`. Strings are JavaScript strings; lengths, indices and
  slicing are measured in UTF-8 bytes, slicing inside a character panics like
  Rust, and `chars` iterates code points.

### 5.7 Panics and bounds

- **Strategies:** `panics` is `throw` (a `RustPanic` error unwinds, running the
  destructors of every scope it leaves, as `panic = "unwind"` does), `abort` (the panic is
  reported as Rust's default hook reports it and ends the process where it is, as
  `panic = "abort"` does) or `immediate-abort` (it ends the process with nothing reported).
  The runtime is the program's, so `panics` is set in `[translation]` alone, and every module
  of the program tells the runtime when it aborts. Under either abort nothing unwinds: no
  destructor runs and the line waiting on standard output is lost with the process, and an
  island is compiled with the same strategy, its hook handing the host the panic that ends it.
  `bounds` is `checked` (indexing by a position, `unwrap` and `expect` check what they
  reach, as Rust's do) or `unchecked`, for any scope: the author promises that what each
  reaches is there, as `get_unchecked` and `unwrap_unchecked` take the author's word, and
  nothing is checked. An element of an array or a vector is then read and assigned as it is,
  with no reference object, and the message of an `expect` is still evaluated, since Rust
  evaluates it whether the value is there or not. Where the promise is broken the program is
  wrong, as Rust's is: a read past the end gives `undefined`. A range still checks, and so do
  the records generic code indexes through; checking a promise that holds changes nothing.
- **Default:** what the profile's `panic` says, so a crate built to abort aborts, and
  `checked`, with Rust's panic messages. A binary's
  entry module catches a panic that reaches `main`, prints it to standard error
  and exits with status 101; an `Err` returned from `main` prints as
  `Error: {err:?}` and exits with status 1. A destructor that panics while a panic unwinds
  aborts the process, as Rust's cleanup does; the destructors after one that panics on a
  normal exit still run. `std::process::exit` and `std::process::abort` run no destructor,
  in a browser too, where each ends the program by an exception that passes every cleanup
  by, and a trap in an island aborts the program, as Rust aborts by trapping there.

### 5.8 Structs, impls and enums

- **Translation:** a data type plus an object of functions taking `self`, never a class: what a
  type does is functions of a module, so a bundler keeps only those a program calls. Fieldless
  enums are string literal unions, others a union tagged by `tag`, a field of that name taking
  another. A TypeScript `enum` is not used: it is syntax a tool must compile rather than erase.
  `mem::discriminant` is the integer its enum's
  discriminants are, with that integer's records and a `Debug` that names it; of a type
  parameter or of a type that is no enum of the program's, it is an error.

### 5.9 Traits and generics

- **Translation:** each impl's methods live under the trait name (`Point.Display.fmt`), and
  generic code receives an implementation record for each bound. `dyn Trait` and `impl Trait`
  resolve to the trait's interface type. A generic function takes, after its operands, its
  const parameters, a dictionary for each bound, and one optional drop function
  for each type parameter whose values may need dropping. A generic impl's
  record is a factory taking the same for the impl, and a trait method takes
  them for the generics it declares itself. `impl Trait` is its hidden type.
  A pointer to a trait object is a fat pointer, `{ data, vtable }`, as in Rust:
  for `&dyn Trait` and `Box<dyn Trait>` the data is the concrete value, and for a
  trait object behind `Rc`, a cell, a lock or a guard it is those wrappers, so
  `Rc<RefCell<T>>` coerces to `Rc<RefCell<dyn Trait>>` and keeps sharing its
  allocation, and what a lock's method gives, inside a result or a lock's error, is paired
  with the vtable again. A struct of the crate whose last field is the trait object is such a
  wrapper: the struct is the data, its other fields are read out of it, and its
  last field is a pair of that field and the vtable. Its destructor receives the rebuilt
  unsized struct before that object's field is dropped. A generic function that
  holds a type parameter in a struct reads the struct as its own, so a trait
  object as that parameter is rejected; one that takes `&T` is handed the object,
  and a record of `T`'s bound that calls through the object's vtable. A trait
  object names its trait's associated types (`dyn Source<Item = u8>`), which its
  vtable's methods give; a method generic of its own is bound `Self: Sized`, as
  Rust asks of a trait with objects, and is no method of the object. An object of
  an iterator trait is the runtime's iterator of its items, behind a box or a
  reference; one of auto traits alone (`dyn Send`) is a pair whose vtable holds
  only drop glue. `dyn Any`'s vtable holds the identity of its value's type: the
  hash rustc's `TypeId` holds of the type, which `TypeId::of`, `is` and the
  downcasts compare, and which a bound by `Any` hands generic code, or, of a type
  built of its parameters, its callers hand it whole with its layout. Swift holds it
  as Rust's two words, so a `TypeId` hashes, orders and writes as Rust's; the
  TypeScript runtime holds it as text and refuses those. The vtable holds the trait's methods, each supertrait's record by
  name (which makes upcasting a spread), and the concrete type's drop glue. A
  standard type has the record of each trait it implements that a bound can ask
  for, `FromStr` among them, so `text.parse::<T>()` and `T::from_str` in generic
  code parse through the record of the bound. A bound by a trait nothing calls a
  method of (`Send`, `Sync`, `Unpin`, `Any`) hands nothing on, and a standard
  supertrait's record is handed beside its bound's (`Clone` beside `Copy`,
  `Borrow` beside `BorrowMut`, `Iterator` beside `DoubleEndedIterator`). A
  standard method generic over an iterator or an iterable (`Sum::sum`,
  `Extend::extend`) takes it, its record and its glue, as a trait method of the
  crate takes its own generics.

### 5.10 Naming

- **Translation:** a value's `snake_case` name in `camelCase`, an inherent `new` as `make`.
  Every binding is handed out from the names already in
  scope: a taken name gets a number (`value2`) and a reserved word an underscore
  (`try_`). The runtime's names are taken in every module, so a local called
  `ok` becomes `ok2`, and a runtime export is imported under a `Mirror` alias
  only when an item of the module has its name. Names the compiler makes up by
  position (`dictionary0`, `argument1`) have a shape nothing else is given.

### 5.11 Collections and iterators

- **Translation:** `Vec`, arrays and slices are JavaScript arrays operated on by the
  runtime; maps and sets are runtime classes of fields, operated on by the functions of
  their namespaces; iterators are lazy, in Rust's evaluation order. A hash map or
  set of `RandomState` iterates in the order of insertion, which is one order its
  random hasher can give. One with a hasher of its own keeps its entries in a port
  of hashbrown's table, control byte for control byte: each key goes where its
  hash puts it, a probe compares keys in the order Rust's does, a bucket freed
  inside a full group becomes a tombstone, and a table of tombstones rehashes in
  place, so the map iterates in Rust's order. The table reads its control bytes in
  the groups of the target the crate is compiled for (sixteen with SSE2, eight with
  NEON or hashbrown's generic word, whose arithmetic also matches the byte above a
  match). Either map hashes a key once for each operation, as std's does, nothing
  to look one up in an empty map, and every key again when its table grows or
  rehashes, at the sizes std's grows at, which follow the size of an entry;
  generic code is handed that size by its callers, and where nothing can hand it
  (a trait's method generic over the key, a destructor), the table grows as for
  entries of four bytes or more. The state a map makes its hashers with is kept,
  cloned and dropped as Rust's is, before the entries it hashes.
  A value's `Hash` makes the calls on its hasher that Rust's makes, call for
  call, so a hasher sees what Rust's would: `DefaultHasher` is SipHash-1-3 with
  the keys `new` gives it, and its `finish` is Rust's. A hasher of the program's
  is wrapped where generic code takes it, its impl's methods called and Rust's
  defaults written for the rest; generic code may take one only as a hasher, by
  itself or borrowed, and never give it back, since what it holds is the wrapper.
  A `BTreeMap` and a `BTreeSet` are a port of std's B-tree: a search compares a key
  with the keys of the nodes Rust's tree of the same shape holds, in its order,
  and the tree is split, merged and rebalanced as Rust's is. The sorts, selection and `BinaryHeap` are ports of Rust's: they compare in Rust's
  order, leave equal elements of an unstable sort where Rust does, and leave a slice as Rust's
  guards do when a comparison panics. Which small sort and partition they use follows the
  layout of the element type, which the compiler gives each call. Generic code is handed the
  layouts of the types built from its parameters that it sorts by whoever calls it, or builds
  the record of its impl, as it is handed dictionaries; a method of a trait that sorts values
  built from its own type parameters is handed them by each call through the trait, which
  knows those parameters, and a destructor that sorts one captures that layout where its value
  is built, since drop glue otherwise knows nothing to hand it. An iterator gives the size hint Rust's does, which is what a
  collection reserves by, also through the record generic code is handed. A
  standard iterator is typed as the runtime's class for its Rust type, and its
  clone is a function of the runtime's for that class, which the compiler hands
  the records of `Clone` the type's impl asks for: of the iterator it adapts, the
  closure it calls, the values it holds. What it borrows is shared. `cycle` keeps
  such a clone and runs a clone of it again each time it ends, as Rust's does. `fuse` drops an
  iterator that is not `FusedIterator` when it ends, and so do `flatten` and `flat_map` the
  iterator they flatten, through the fuse Rust's hold it by; `chain` drops each half when it
  ends, and `flatten` each inner iterator, as Rust's do. A value that is iterated through
  `IntoIterator` and is not the standard library's, one of the program's or one generic code
  is handed, is made an iterator by its own `into_iter` and stepped by that one's `next`,
  through the record of `IntoIterator` generic code is handed like any other: wherever the
  standard library takes `impl IntoIterator`, in a `for` loop, and as what `flatten` and
  `flat_map` flatten. What an `extend` or a formatter's `entries` consumes is dropped once it
  ends, or as a panic unwinds out of it.

### 5.12 Modules and output layout

- **Strategies:** the import extension style (`imports`: `ts`, `js` or `none`) and the
  runtime library specifier (`runtime`), for the whole program, as every module names the
  others alike.
- **Default:** one ES module per Rust module, with `.ts` relative imports and
  the runtime imported from `@rydshift/mirror`. A library crate's root is
  `index.ts`; a binary crate's is `bin/<name>.ts`, an entry module that runs
  `main`.

### 5.13 Formatting

- **Scope:** `format!`, `println!`, `write!`, `Display` and `Debug`.
- **Strategies:** `exact` (the runtime implements Rust's format specification,
  including width, precision, alignment, `{:?}` and `{:#?}`) or `template`, for any scope:
  `format_args!` is one template literal, made where the arguments are. An integer, a `bool`,
  a `char` and text are written into it as they are, which is what their `Display` writes, and
  any other value by its `Display` (`Fmt.shown`), once for each placeholder and in their order,
  as Rust's formatting writes them, so a float is written as Rust writes it. A placeholder with a
  width, a precision, a fill, an alignment, a sign, `0` or `#`, or one of any trait but
  `Display`, is rendered by the exact formatter and inserted into the template. What differs is
  when the text is made: where the arguments are, not where they are written, so an implementation
  that fails on its own panics there.
- **Default:** `exact`. An implementation that fails on its own, giving `fmt::Error` where
  nothing it wrote to did, ends the write there: `write!` into a `String` gives the error with
  what was written kept, and `format!`, `to_string` and printing panic, with Rust's messages.

### 5.14 Async and concurrency

- `async fn` and async blocks translate to lazy futures that make progress only
  when polled, as in Rust. A platform operation that gives a promise gives a
  future over it (§5.18), and the browser crate's `spawn_local` polls a future on
  the event loop, again whenever its waker is woken.
- Threads are WebAssembly: an island compiled with wasm threads over shared
  memory, never workers, which share no memory and would give each thread a copy
  of what it captures. Each thread is a worker that instantiates the island over
  that memory, started by one that never waits, and a page that uses them is
  served cross-origin isolated and runs the island in a worker, since its main
  thread may not wait. Workers are the browser crate's, for running code off the
  page's thread with messages both ways (`multithreading.md`).
- An `.await` is the future's poll, looped while it is pending, yielding between
  polls: the loop rustc writes for it, without the `match` around each poll.
- A function reachable from outside its crate that gives a future, such as a
  public `async fn` or an async method of a public type, is exported twice: under
  its own name it gives a JavaScript caller a promise, which the runtime drives on
  the event loop, polling on a microtask and again whenever the future's waker is
  woken, and which a panic rejects; under `<name>Future` it gives the future, which
  every Rust caller, in its crate or another, calls.
- **Default:** futures are generator-backed and polled by the program, so
  executors written in Rust work unchanged.

### 5.15 Dependencies

- Every dependency is translated, by the same compiler and to the same standard
  as the user's crate. There is no second mode with different rules for
  third-party code.
- What is generated of a dependency is what the user's crate reaches of it, and
  whatever that reaches in turn. An item that cannot be translated fails the build
  only where something translated reaches it, and the error names the item that
  reaches it and where in the dependency the cause is.
- Widely used crates are translated ahead of time and published as packages on
  JSR. A registry records which crate versions and feature sets have a published
  translation; a dependency found there is imported from its package, and one
  that is not is translated as part of the build.
- Generic code takes dictionaries instead of being monomorphized, so one
  published translation serves every instantiation. A translation is specific to
  a crate version, a feature set and the compiler's naming and calling
  conventions, so the registry is keyed by all three. An entry also lists the
  items its translation lacks, which a build that reaches one refuses. It names
  each by its path within its crate, which every build of the crate gives it: the
  crate's own identity is cargo's, and differs with each profile and dependency
  graph the crate is built in.
- A dependency's functions that need an island are compiled into the island of the
  package that reaches them: a program has one island, and one copy of each static.
  A crate with an island is therefore never published: the program's island would
  hold its statics a second time.
- Procedural macros and build scripts run natively during analysis and are never
  translated.

### 5.16 WebAssembly

- **Scope:** Rust that JavaScript cannot express exactly: `unsafe` memory, raw
  pointers, unions, layout queries, SIMD, threads. WebAssembly is not a way to consume a
  dependency; dependencies are translated (5.15).
- **Opt-in:** `islands = true` in `rydshift.toml`, or `--islands`. Without it, code that needs
  WebAssembly is rejected at its span: the Rust is too complex to compile without
  WebAssembly, and the fix is to opt in or to simplify the code or its
  dependencies.
- **Ports first:** whatever TypeScript can compute exactly is ported, even where
  WebAssembly would be faster, so that it never depends on the opt-in. Float math
  is the first case (5.1).
- **Runtime kernels:** the float functions the port computes slowest, compiled from
  Rust's own to WebAssembly and carried by `@rydshift/mirror` in a second entry,
  `@rydshift/mirror/kernels`, which compiles them as it loads. A build without WebAssembly uses the port; a build with it
  calls the kernel, with identical results and less time per call. On a build without
  it, the compiler notes which such functions the crate calls. A function becomes a
  kernel only where no faster port can be written exactly: `hypot` and `cbrt` got one
  instead. The standard library compiled the same way is the reference every port is
  verified against.
- **Islands:** a function the compiler cannot translate, whose signature can
  cross the boundary, is compiled by rustc and called through a generated
  TypeScript function of the same name and signature. The rest of the crate is
  translated as usual. The whole crate is compiled a second time for
  `wasm64-wasip1`, or `wasm64-wasip1-threads` when anything set aside runs
  threads, WASI with 64-bit memory, so a pointer is as wide as where the crate
  is analysed, with one export written into it for each island function, so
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
  through the program's own output, in order. A pointer is as wide there as
  where the crate was analysed, so `usize` and `isize` cross as the values they
  are, and a layout query whose answer differs between the two targets stops the
  build at the query. What is written into the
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

### 5.17 Callers of the translated code

- **Scope:** who calls generated code. A program is Rust from end to end: it is
  started by its entry point, and JavaScript calls into it only where the
  platform calls a closure the program handed it through `rydshift::web`,
  whose binding converts each value.
- **Rule:** nothing is checked on entry. rustc checked the type of every
  argument at every call, and the generated code takes that as given, as the
  Rust does. What hand-written JavaScript passes to a generated function is
  outside what the translation is defined for.
- **Exports:** a generated module exports what Rust exposes and what another
  generated module imports.

### 5.18 The browser

- **Scope:** Rust that drives a page: the DOM, events, timers, `fetch`, storage,
  and every other API of the platform.
- **Bindings:** `rydshift::web` is ordinary Rust, generated from webref's
  WebIDL. Each item carries `#[rydshift_tool::web(..)]`, which only rydshift reads: a
  handle type per interface, a function per way a member can be called, a struct
  per dictionary, an enum per enumeration, union and set of exceptions. A call of a
  binding is the platform's own operation in the generated code
  (`element.textContent = text`), each value converted where its representation
  and the platform's differ. An operation of more arguments than a Rust function
  takes in the tree takes a struct of them by name, handed as the arguments in
  order. Without a browser no value of a handle exists, so nothing reached from
  one runs natively.
- **Engines:** browser-compat-data decides what is generated. What is Baseline
  widely available is plain; what only some engines ship takes a token that only
  `detect` gives, `Option` of it, so rustc makes the program handle the engine
  that lacks it; what no engine ships, or what the data do not know, is left out.
  A member of a dictionary or a value of an enumeration only some engines take is
  held with its token. Its detection calls each operation that takes it, stopped
  before the operation runs: the platform converts every argument first, reading a
  dictionary's members in a fixed order, so a probe hands objects that report what
  is read and throw at whatever is read after the probed place. Where nothing is
  read after it, nothing can detect it: such a member is a plain field, which an
  engine that does not know it ignores, and such a value is taken only from one
  the platform gave, since an engine rejects a value it does not know.
  A difference only in behaviour is typed to what every engine does: a promise
  only newer engines give is `Option` of its future, an event an engine still
  dispatches as a parent interface is typed as the parent, and so is what a member
  gives where an engine shipped the member before the subclass the specification
  now names. What the data cannot say and the engines were seen to do, such as a
  member of a dictionary an engine leaves out, is a table the web testground's tests
  check in each engine.
- **Throwing:** a member returns `Result` of what its specification's algorithm
  throws or rejects with, read from webref's extracted algorithms through what
  they call. Where there is no algorithm, Gecko's IDL says whether it throws but
  not what, and a promise may reject with anything. Any other exception is a
  panic.
- **Types:** the TypeScript declarations of every bound interface are generated
  from the same IDL, so generated code type-checks against exactly what is bound,
  without `lib.dom`. A member only some engines ship is optional in them. What
  the platform takes is declared as broadly as it takes it (any function where it
  calls back, any iterable for a sequence, a `URL` for the text of one), and a
  scope's constructors are globals rather than members of its interface, so a
  value TypeScript's own library types is one of the bindings' where the two
  agree on the platform.
- **Islands:** an island has no browser. Island code that calls a binding is an
  error where it does.

## 6. Non-goals

- Translating `unsafe` code, raw pointers and FFI to JavaScript. They have no
  exact JavaScript form; they are candidates for WebAssembly modules called from
  the generated code.
- Lifetimes in the output. They are checked by `rustc` and erased.
- Complete coverage of `std`. Coverage grows from what real code uses, and
  anything uncovered is rejected.
