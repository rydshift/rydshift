# Translation decisions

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
