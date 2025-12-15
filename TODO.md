# Vanilla Playground - Issues to Fix

## Transpiler Issues Found During E2E Setup

### 1. `Self` Not Resolved in Impl Blocks
**Error:** `Cannot find struct 'Self' in this scope. (in crate) [in Block scope]`

When using `Self` in impl blocks (e.g., `Self { ... }` in constructors), the transpiler fails to resolve `Self` to the implementing type.

```rust
impl User {
    pub fn new(id: u32, name: String, email: String) -> Self {
        Self {  // <-- Self not resolved
            id,
            name,
            email,
            active: true,
        }
    }
}
```

### 2. Struct Field Access on Unknown Types
**Error:** `Struct '{unknown}' has no field named 'id'.`

When the struct type isn't properly resolved, field access (e.g., `self.id`) fails because the type is `{unknown}`.

### 3. Stdlib Registry Parse Error
**Warning:** `Could not load stdlib registry: Parse error: Failed to read metadata for project 'rydshift_bd4218dd9a77518d': Serialization error: invalid type: enum, expected any valid JSON value`

The stdlib registry fails to load, which may cause standard library types to not be recognized.

### 4. Codegen Panic on Unknown Types
**Panic:** `Codegen encountered ResolvedType::Unknown - this indicates a type resolution failure in semantic analysis`

When semantic analysis fails to resolve types, codegen panics instead of gracefully handling the error or emitting placeholder code.

---

## Test Setup Blocked By

These issues prevent creating proper e2e tests because even simple Rust code with impl blocks cannot be transpiled.

**Minimal reproduction:**
```rust
pub struct Counter {
    value: i32,
}

impl Counter {
    pub fn new() -> Self {
        Self { value: 0 }
    }
}
```

## Workaround Attempted

- Created simple Rust module at `playground/vanilla/rust/src/lib.rs`
- Used `--no-expand` flag since it's a standalone crate
- Made crate standalone with `[workspace]` in Cargo.toml

## Next Steps

1. Fix `Self` resolution in impl blocks
2. Ensure struct types are properly registered before field access analysis
3. Fix stdlib registry JSON parsing
4. Make codegen handle unknown types gracefully (emit `any` or error comment instead of panicking)
