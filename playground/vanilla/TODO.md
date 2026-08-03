# Vanilla Playground - Issues

## Fixed

### 1. `Self` Not Resolved in Impl Blocks
**Fixed in:** `rydshift/src/semantic/analyze/items/impl.rs` and `rydshift/src/semantic/analyze/expr/expr_struct.rs`

**Problem:** When using `Self` in impl blocks (e.g., `Self { ... }` in constructors), the transpiler failed to resolve `Self` to the implementing type.

**Solution:**
1. In `impl.rs`: Changed `enter_function` to `enter_method` when analyzing method bodies, which preserves the self type name in the function context.
2. In `expr_struct.rs`: Added special handling for `Self` in struct literals - when the struct name is "Self", it now resolves to the current impl's type name using `current_self_type_name()`.

### 2. Struct Field Access on Unknown Types
**Fixed by:** The Self resolution fix above. Once Self is properly resolved, field access works correctly.

### 3. JavaScript Namespace Exports Missing
**Fixed in:** `rydshift/src/codegen/javascript/mod.rs`

**Problem:** When generating JavaScript (not TypeScript), struct namespaces like `User` and `Counter` were declared with `var User = {}` but never exported, making them inaccessible from other modules.

**Solution:** Added `export { TypeName }` named exports after each namespace IIFE in `make_js_namespace()` function.

---

## Remaining Issues

### 4. Stdlib Registry Parse Error
**Warning:** `Could not load stdlib registry: Parse error: Failed to read metadata for project 'rydshift_bd4218dd9a77518d': Serialization error: invalid type: enum, expected any valid JSON value`

The stdlib registry fails to load, which may cause standard library types to not be recognized. This is a non-blocking warning.

### 5. Codegen Panic on Unknown Types
**Panic:** `Codegen encountered ResolvedType::Unknown - this indicates a type resolution failure in semantic analysis`

When semantic analysis fails to resolve types, codegen panics instead of gracefully handling the error. Should emit placeholder code or error comments instead.

---

## Test Summary

- **Unit tests:** 20 passing (deno test)
- **E2E tests:** 20 passing (playwright)

Tests cover:
- User struct (create, isActive, deactivate, displayName)
- Counter struct (make, withValue, get, increment, decrement, add, reset)
- Status enum (discriminated union)
- Math functions (add, multiply, factorial, isEven)
- String functions (greet)

---

## Architecture Note

The Rust-to-JavaScript boundary can only be crossed at compile time. JavaScript cannot maintain type promises that Rust expects at runtime. Therefore:

1. **Rust code** (`rust/src/lib.rs`): Contains pure data models and business logic
2. **Generated JavaScript** (`generated/lib.js`): Transpiled library code
3. **DOM glue** (`public/app.js`): Minimal JavaScript that imports the generated library and wires up DOM interactions

This separation keeps Rust code focused on type-safe logic while acknowledging that DOM interaction requires JavaScript.
