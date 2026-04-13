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

### 10. Blanket Impl Bounds — Read where_predicates
**File:** `rydshift/src/registry/convert.rs:793-840`

`extract_blanket_bounds` was reading bounds only from `params[*].kind.type.bounds`, but real rustdoc v57+ emits blanket bounds in `where_predicates` (e.g. `impl<T> ToString for T where T: Display`). The function returned empty for **every** real blanket impl. Now reads both locations and skips `?Sized`-style "maybe" modifiers. Verified end-to-end: `(ToString, Display)` is now correctly extracted from real `std.json`.

### 11. Blanket Impl Path Matching — Simple-Name
**File:** `rydshift/src/registry/db.rs:686-700, 778-786`

`find_method`'s blanket-impl resolution compared paths via exact-match plus a `::` suffix check. Real rustdoc uses simple trait names everywhere (`Display`, `ToString`), so the comparison frequently failed. Now matches by trailing `::` segment via a `trait_simple_name` helper.

### 12. Stdlib Cache Loading — Upsert + Numeric Round-Trip
**Files:** `rydshift/src/registry/db.rs:205-269, 280-360`, `rydshift/src/registry/symbol.rs:26-43`

Two bugs blocked the stdlib registry from loading at all:

- **Duplicate symbol IDs:** `db.create()` rejected duplicate record IDs. Stdlib paths like `i128::shr_assign` collide because the type has many `ShrAssign<X>` overloads that all hash to the same path. Switched `store_symbol`, `store_impl`, `store_blanket_impl`, `store_reexport`, and `store_meta` to `db.upsert()` — last write wins, which is functionally correct.
- **`SymbolId(usize::MAX)` overflows i64:** SurrealDB stores integers as `i64`. `usize::MAX` round-tripped as `-1` and crashed deserialization with `Value -1 is out of range for type usize`. `SymbolId::stdlib_placeholder()` and `SymbolId::crate_root()` now use `i64::MAX as usize` so the value fits.

After these fixes, `rydshift --registry` loads stdlib symbols cleanly with no errors.

### 13. Stdlib Registry Catastrophic Slowness — Caching + Indexes
**Files:** `rydshift/src/registry/db.rs`, `rydshift/src/registry/symbol.rs`

After fix #12 made the stdlib registry actually load, semantic analysis on `hyper_complex.rs` took **627 seconds** for 418 lines. Three independent perf bugs were stacked:

- **`load_crate("std")` and `load_crate("core")` ran on every invocation**, deserializing ~50K + ~50K symbols into memory just to populate `external_impls`. Removed; the on-demand cached DB path replaces it.
- **`get_symbols_by_name`, `get_symbol_by_path`, `get_impls_for_type`, `get_blanket_impls`, and `find_method` had no in-process cache.** Added a `Mutex<ReadCache>` on `RydshiftDb` that memoizes all five. Cache entries are cleared on `clear_module`.
- **No SurrealDB indexes on the stdlib tables.** Every `WHERE simple_name = $name` was a full table scan over 50K records. `RydshiftDb::open` now defines indexes on `simple_name`, `path`, `type_path`, and `kind` for both `std` and `core`.

Result on `hyper_complex.rs` (cold cache, warm DB): `parse 10ms / stdlib_init 176ms / visit_file 475ms / total ~660ms` — a **~1300×** speedup over the broken state. Added `RYDSHIFT_TRACE=1` for per-phase + per-item timings.

### 14. Pattern Codegen Empty-Vec Panic
**File:** `rydshift/src/codegen/typescript/pattern/mod.rs:299`

`combine_conditions` did `conditions.drain(..1).next()?` which panics on empty input (`range end index 1 out of range for slice of length 0`) instead of returning `None`. Replaced with `let mut iter = conditions.into_iter(); let first = iter.next()?;`. This unblocked `option_types.rs` and `match_expressions.rs` (both were panicking in codegen with the same backtrace).

### 15. Pattern Destructuring Binds Generic Params (infrastructure)
**File:** `rydshift/src/semantic/analyze/patterns.rs`

`analyze_pattern_with_type` now handles `(syn::Pat::TupleStruct, _)` for prelude variants. When matched against a known `Result<T, E>` / `Option<T>` type, it extracts the variant's field types from the type hint via the new `prelude_variant_field_types` helper, so `Ok(n)` on a `Result<i32, _>` binds `n: i32`. The wiring at `expr_match.rs` and `expr_if.rs` to actually pass scrutinee types was reverted while hunting the perf hang — needs to be re-added now that the perf issue is fixed.

## Test Runner Status

**25 / 27 passing** (`./target/debug/test-runner --skip-ts --skip-lint --no-behavioral`).

Remaining failures, both intentional fail-loud panics on `ResolvedType::Unknown` in codegen:

- `hyper_complex.rs` — closures-as-values not yet implemented (99 "Calling complex expressions" errors), reference-cast and field-mismatch errors on stdlib generics
- `ultra_complex.rs` — same closure-as-value gap, plus a few Rc/RefCell field-type mismatches and ref-lifetime mismatches

## In Progress

### Re-wire scrutinee type into match/if-let pattern analysis
Infrastructure (#15) is in place but the call sites in `expr_match.rs` and `expr_if.rs` still call the type-less `analyze_pattern`. Re-wire to `analyze_pattern_with_type(pat, &scrutinee.resolved_type)` so `Ok(n) if n > 100` stops emitting `Unknown does not implement PartialOrd` warnings.

## Remaining Issues

### Closures as values
99 occurrences of `Calling complex expressions (like closures) is not yet supported` block `hyper_complex.rs` and `ultra_complex.rs`. Significant feature work — function pointer / closure call sites need first-class support.

### Struct Field Access on Unknown Types
`Struct '{unknown}' has no field named 'id'` — downstream of type resolution. Should reduce as registry and Self resolution improve.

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
