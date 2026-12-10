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
take, and what each costs in parity. Sections 1 to 3 and 6 are here; the rest are:

- [`decisions.md`](decisions.md): §4, what a translation decision is, and how one is
  configured and resolved.
- [`catalog-language.md`](catalog-language.md): §5 to §5.9, the decisions about the
  language.
- [`catalog-library.md`](catalog-library.md): §5.10 to §5.18, the decisions about the
  library, the output and the platform.
- [`generic-islands.md`](generic-islands.md): how a generic function that needs an island is
  called by the program, at proxies that reach the program's own implementations.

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

## 6. Non-goals

- Translating memory reached through a raw pointer, and FFI, to JavaScript:
  pointer arithmetic, reading and writing raw memory, an integer made a pointer
  and a cast that reads memory as another type. They have no exact JavaScript
  form; they are candidates for WebAssembly modules called from the generated
  code. A raw pointer at a whole value has one, and is translated as the
  reference it was made of.
- Lifetimes in the output. They are checked by `rustc` and erased.
- Complete coverage of `std`. Coverage grows from what real code uses, and
  anything uncovered is rejected.
