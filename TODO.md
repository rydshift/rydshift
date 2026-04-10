# Rydshift — Status & Issues

## Fixed This Session

### 1. Self Resolution in Impl Blocks
**File:** `rydshift/src/semantic/analyze/items/impl.rs:42-44`

`Self` is registered as a symbol alias in the impl scope pointing to the struct's SymbolId. `Self { value: 0 }` constructors now resolve correctly.

### 2. Codegen Panic Context
**Files:** `rydshift/src/codegen/typescript/types.rs`, `rydshift/src/codegen/javascript/types.rs`

`ResolvedType::Unknown` panic now includes `#[track_caller]` and caller location. The panic is intentional — it catches upstream type resolution failures.

### 3. SurrealDB 3.0 Migration
**Files:** `rydshift/src/registry/db.rs`, `rydshift/src/registry/symbol.rs`

- All registry types derive `SurrealValue` for native DB serialization
- Manual `SurrealValue` impl for `SymbolInfo` (stores as JSON string internally due to `#[serde(skip)]` on `param_patterns` and `HashMap<SymbolId, _>` keys which SurrealValue doesn't support)
- Reads/writes use `ModuleRecord` directly instead of `serde_json::Value` intermediary
- `module_needs_rebuild` and `is_empty` auto-heal stale 2.x caches
- `clear_module` tolerates non-existent tables
- `&String` → `.as_str()` for SurrealDB 3.0 `RecordIdKey`

### 4. Stdlib Registry — Separate core/std Tables
**Files:** `rydshift/src/registry/stdlib.rs`, `rydshift/src/registry/db.rs`, `rydshift/src/registry/convert.rs`

- `core` and `std` loaded as separate DB tables (was previously only `std`)
- Re-exports stored as `ModuleRecord::Reexport` record links pointing to source table
- `BlanketImpl` records extracted and stored (e.g. `impl<T: Display> ToString for T`)
- Read methods (`get_symbol_by_id`, `get_symbol_by_path`, `get_symbols_by_name`) follow reexport links
- `find_method` checks blanket impls after concrete impls

### 5. Stdlib Registry — Real Rustdoc JSON
**File:** `rydshift/src/registry/stdlib.rs`

- Uses `rust-docs-json` nightly component for real rustdoc JSON (includes all impls, blanket impls, method signatures)
- Auto-installs `rust-docs-json` component if missing
- Checks nightly sysroot first, then stable, then tries auto-install
- Removed the `pub use std::*;` wrapper crate approach (produced incomplete JSON without impl blocks)

### 6. Rustdoc JSON Parser — Format v57 Compatibility
**File:** `rydshift/src/registry/parser.rs`

Incremental fixes to parse real rustdoc JSON (format v57):
- Removed `#[serde(tag = "kind")]` from all enums — v57 uses serde's default externally tagged format
- `RawStructKind`: mixed format (`"unit"` string vs `{"tuple": [...]}` / `{"plain": {...}}` objects) — uses `#[serde(untagged)]`
- `RawVariant`: now a struct with `kind: RawVariantKind` + `discriminant` — same mixed format as structs
- `RawAttribute`: `#[serde(untagged)]` enum accepting strings or `HashMap<String, Value>` objects
- `QualifiedPath.args`: `Box<RawGenericArgs>` → `Option<Box<RawGenericArgs>>` (can be null)
- `RawPath.id` and `RawType::ResolvedPath.id`: added `deserialize_id` for integer IDs
- `RawImpl`: `negative` → `is_negative` (alias), added `is_synthetic` field
- `RawMacro`: `#[serde(transparent)]` wrapper around String (was struct with named field)

### 7. Type Inference for Prelude Variants
**File:** `rydshift/src/semantic/analyze/expr/expr_call/mod.rs`

`Ok`, `Err`, `Some`, `None` now infer missing generic params from:
1. Explicit expected type (if provided by caller)
2. Current function's return type (from `fn_stack`)

E.g. `Ok(42)` in a `-> Result<i32, String>` function produces `Result<i32, String>` instead of `Result<i32, Unknown>`.

### 8. Codegen Unknown Type Guards
**Files:** `rydshift/src/codegen/typescript/expressions/expr_macro.rs`, `rydshift/src/codegen/typescript/expressions/expr_constructor.rs`

`vec![]` macro codegen and generic constructor codegen skip type annotations when inner type is `Unknown` — prevents codegen panic while keeping the panic for top-level Unknown types.

### 9. Rustdoc JSON Parser — Full v57 Compatibility
**Files:** `rydshift/src/registry/parser.rs`, `rydshift/src/registry/convert.rs`

Parser now fully parses real `core.json` (52498 items) and `std.json` from nightly's `rust-docs-json`:
- `RawVariantKind::Struct` — changed from flat `Vec<String>` to `RawStructPlainFields` struct (v57 uses `{"struct": {"fields": [...], "has_stripped_fields": bool}}`)
- `RawStructPlainFields` — added `has_stripped_fields` field
- `RawTrait` — renamed `is_object_safe` to `is_dyn_compatible` (v57 field name change)
- `RawFunction` — added `header: Option<RawFunctionHeader>` for const/unsafe/async info
- `RawFunctionHeader.abi` — changed from `String` to `RawAbi` enum (v57 uses both `"Rust"` and `{"C": {"unwind": false}}`)
- `RestrictedVisibility.parent` — added `deserialize_id` for integer IDs
- `RawItemKind` — added `primitive`, `union_`, `proc_macro`, `trait_alias` fields with corresponding structs
- convert.rs — uses `header.is_async` instead of hardcoded `false`; updated variant struct field access
- Fixed all 35 unit tests for v57 externally-tagged format
- Added integration tests that parse real `core.json` and `std.json`

## In Progress

### Blanket Impl Method Resolution
Infrastructure is in place (stored in DB, checked during `find_method`). Parser now fully loads real rustdoc JSON. Next step: verify blanket impls are correctly extracted and stored, and that `find_method` resolves trait methods.

## Remaining Issues

### Method Resolution for Trait Methods
Methods like `.to_string()` (from `ToString` via blanket impl `impl<T: Display> ToString for T`) may now work with the parser fix. Needs testing to verify the full chain: parser → conversion → DB storage → method lookup.

### Struct Field Access on Unknown Types
`Struct '{unknown}' has no field named 'id'` — downstream of type resolution. Should reduce as registry and Self resolution improve.

### `if`/`else` Branch Type Mismatch Warnings
`Err(...)` branches still show `Unknown` for the ok-type param when `.to_string()` (or similar) isn't resolved. Root cause is method resolution, not the type inference logic.

## Project Structure Changes

- `test-harness/` and `scripts/` moved into `tooling/` crate
- `test-runner` binary moved from `rydshift` to `tooling`
- Workspace members: `mirror/rust`, `rydshift`, `rydshift_derive`, `tooling`, `tooling/test-harness`
- Updated all relative paths in ts-runner, test-cases, scripts
- Updated `AGENTS.md` and `README.md` references

## Dependencies

- `surrealdb` 3.0.5 with `kv-rocksdb` feature
- `surrealdb-types` 3.0 for `SurrealValue` derive
- Requires `rustup component add rust-docs-json --toolchain nightly` for stdlib type resolution
