# Unified Symbol Table with SurrealDB Backing

## Goal

Unify `TypeRegistry` and `SymbolTable` into a single serializable system:
- **Single type representation** - `SymbolInfo` replaces both old `SymbolInfo` and `RegistryItem`
- **SurrealDB storage** - All symbols directly serializable to/from DB
- **Each crate** becomes a `ModuleContext` in `ProjectContext`
- **Remove `TypeRegistry`** - unified module-based resolution

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      RydshiftDb                             │
│  (Single SurrealDB client, RocksDB backend)                 │
├─────────────────────────────────────────────────────────────┤
│  Namespace: rydshift                                        │
│  Database:  {project_name}_{hash}  (per-project)            │
├─────────────────────────────────────────────────────────────┤
│  Tables (one per crate/module):                             │
│    - std       : Standard library symbols                   │
│    - core      : Core library symbols                       │
│    - mycrate   : Local crate data                           │
│    - ...                                                    │
├─────────────────────────────────────────────────────────────┤
│  Record IDs within each table:                              │
│    - symbol:{id}        : SymbolInfo definitions            │
│    - impl:{type}:{trait}: Trait implementations             │
│    - meta               : Cache metadata (hash, timestamp)  │
└─────────────────────────────────────────────────────────────┘
```

Each crate = one table. All symbols stored as unified `SymbolInfo`.

---

## Progress

### Phase 1: Remove Generativity ✅ COMPLETE

Removed the `'id` lifetime from all semantic types.

- [x] Remove `generativity` crate dependency
- [x] Change `ModuleId<'id>(pub Id<'id>)` → `ModuleId(pub usize)`
- [x] Remove `'id` from `SymbolInfo`, `ResolvedType`, `ImplInfo`, etc.
- [x] Remove `Guard<'id>` parameters from analyzer functions
- [x] Update all ~100 files with `'id` references
- [x] Rename `NamedType.token` → `NamedType.module`

**Files changed:** `semantic/mod.rs`, `semantic/types.rs`, `semantic/context.rs`,
`semantic/blocks.rs`, `semantic/patterns.rs`, `semantic/statements.rs`,
`semantic/analyze/**/*.rs`, `codegen/**/*.rs`, `main.rs`

---

### Phase 2: Extend SymbolInfo & Add Serialization ✅ COMPLETE

Extended `SymbolInfo` with fields from `RegistryItem` and made all types serializable.

- [x] Add `StructKind` enum (Unit, Tuple, Plain)
- [x] Add `kind: StructKind` to `SymbolInfo::Struct`
- [x] Add `supertraits: Vec<ResolvedType>` to `SymbolInfo::Trait`
- [x] Add `SymbolInfo::Constant { name, ty, value }` variant
- [x] Add `Serialize, Deserialize` derives to all semantic types:
  - `SymbolInfo`, `ImplInfo`, `EnumVariant`, `GenericParamDef`
  - `ResolvedType`, `PrimitiveType`, `NamedType`, `GenericType`, `GenericParam`
  - `ReferenceType`, `FunctionType`, `DereferenceSemantics`
  - `ModuleId`, `SymbolId`

**Files changed:** `semantic/mod.rs`, `semantic/types.rs`,
`semantic/analyze/items/struct.rs`, `semantic/analyze/items/trait.rs`,
`codegen/*/items/item_struct.rs`, `codegen/*/items/item_trait.rs`

---

### Phase 3: Update RydshiftDb for SymbolInfo ✅ COMPLETE

Updated `RydshiftDb` to use `SymbolInfo` instead of `RegistryItem`.

- [x] Change `ModuleRecord::Item` → `ModuleRecord::Symbol`
- [x] Update record ID prefix: `item:{id}` → `symbol:{id}`
- [x] Rename methods: `store_item` → `store_symbol`, `get_item_*` → `get_symbol_*`
- [x] Use semantic `ImplInfo` (with `generic_bindings`) instead of registry's
- [x] Update tests to use `SymbolInfo`

**Files changed:** `registry/db.rs`

---

### Phase 4: Update Rustdoc Parser ✅ COMPLETE

Parse rustdoc JSON directly to `SymbolInfo` (no intermediate `RegistryItem`).

- [x] Create `fn rustdoc_to_symbol_info(raw_item: &RawItem) -> Option<SymbolInfo>`
- [x] Create `fn convert_raw_type_to_resolved(raw: &RawType) -> ResolvedType`
- [x] Handle struct kinds (Unit/Tuple/Plain)
- [x] Parse supertraits for traits
- [x] Parse constants
- [x] Create `fn extract_semantic_impl_info()` for trait impls
- [x] Add `TypeRegistry::from_rustdoc_to_symbols()` method

**Files changed:** `registry/convert.rs`, `registry/stdlib.rs`

---

### Phase 5: Wire RydshiftDb into ProjectContext ✅ COMPLETE

Add DB field to `ProjectContext` and implement crate loading.

- [x] Add `db: Option<Arc<RydshiftDb>>` field to `ProjectContext`
- [x] Add manual Debug impl for ProjectContext (Arc<RydshiftDb> doesn't impl Debug)
- [x] Implement `load_crate(crate_name: &str)` method
- [x] Implement `insert_symbol_at_path()` helper
- [x] Implement `load_impls_from_db()` helper
- [x] Add `SymbolInfo::name()` helper method
- [x] Add `SymbolInfo::is_type()`, `is_callable()`, `as_function()`, `get_inherent_method()`
- [x] Add `RydshiftDb::find_method()` and `find_method_in_stdlib()`
- [x] Add `RydshiftDb::get_symbol_by_path_any_table()` and `get_symbols_by_name_any_table()`
- [x] Add `StdlibRegistry::load_to_db()` for loading stdlib to database

**Files changed:** `semantic/context.rs`, `semantic/mod.rs`, `registry/db.rs`, `registry/stdlib.rs`

---

### Phase 6: Update Resolution System ✅ COMPLETE

Added DB-based resolution as fallback to existing registry resolution.

- [x] Add `resolve_from_db()` helper in SemanticAnalyzer
- [x] Add `resolve_from_db_by_path()` helper
- [x] Add `find_method_from_db()` helper
- [x] Add `type_implements_trait_in_db()` helper
- [x] Add `get_trait_impl_from_db()` helper
- [x] Add `symbol_info_to_resolved_name()` converter
- [x] Update `resolve_ident()` to try DB after registry
- [x] Update `resolve_in_type_namespace()` to try DB
- [x] Update `resolve_from_registry()` in resolve_type.rs
- [x] Add `convert_symbol_info_to_type()` helper
- [x] Update `resolve_iterator_item_from_registry()` in expr_for.rs
- [x] Add `resolve_iterator_item_from_db()` helper
- [x] Update `build_generic_bindings_for_trait()` in helpers.rs
- [x] Add `substitute_generics()` for ResolvedType
- [x] Update `find_registry_method()` in method/resolution.rs

**Files changed:** `semantic/mod.rs`, `semantic/analyze/resolve_type.rs`,
`semantic/analyze/expr/expr_for.rs`, `semantic/analyze/expr/helpers.rs`,
`semantic/analyze/expr/expr_call/method/resolution.rs`

---

### Phase 7: Cleanup ✅ COMPLETE

Removed `TypeRegistry` and `RegistryItem`, making `RydshiftDb` the sole mechanism
for external type resolution. Directory kept as `registry/`.

- [x] Remove `TypeRegistry` struct entirely
- [x] Remove `RegistryItem` and related types from `registry/types.rs` (marked dead code)
- [x] Remove `registry: Option<TypeRegistry>` from `ProjectContext`
- [x] Delete `registry/query.rs` (TypeRegistry query methods)
- [x] Remove registry fallback from all semantic analysis files:
  - `semantic/mod.rs` - removed registry fallbacks in `resolve_ident()`, `resolve_in_type_namespace()`
  - `semantic/analyze/resolve_type.rs` - removed registry methods
  - `semantic/analyze/expr/expr_path.rs` - changed to DB lookup
  - `semantic/analyze/expr/helpers.rs` - removed registry branches
  - `semantic/analyze/expr/expr_for.rs` - removed registry resolution
  - `semantic/analyze/expr/expr_call/method/resolution.rs` - updated to DB only
  - `semantic/analyze/expr/expr_call/mod.rs` - changed registry lookups to DB
- [x] Renamed `analyze_file_with_registry()` → `analyze_file()`
- [x] Updated `analyze_project()` to remove registry parameter
- [x] Directory kept as `src/registry/` (no rename)

**Files changed:** `semantic/mod.rs`, `semantic/context.rs`, `semantic/analyze/resolve_type.rs`,
`semantic/analyze/expr/helpers.rs`, `semantic/analyze/expr/expr_for.rs`,
`semantic/analyze/expr/expr_path.rs`, `semantic/analyze/expr/expr_call/mod.rs`,
`semantic/analyze/expr/expr_call/method/mod.rs`, `semantic/analyze/expr/expr_call/method/resolution.rs`,
`registry/mod.rs`, `registry/query.rs` (deleted), `registry/stdlib.rs`, `registry/convert.rs`, `main.rs`

---

## Testing

- [x] Existing unit tests pass
- [ ] Parity tests pass with DB-enabled resolution
- [ ] Stdlib types resolve (Vec, HashMap, Option, Result)
- [ ] Trait implementations found (Iterator for Vec)
- [ ] Method resolution works (vec.push(), map.get())
- [ ] Cache invalidation works (hash changes trigger reload)
- [ ] Serialization round-trip tests for SymbolInfo

---

## Notes

### Current ModuleRecord Schema

```rust
#[serde(tag = "kind")]
pub enum ModuleRecord {
    Symbol {
        path: String,
        simple_name: String,
        symbol: SymbolInfo,
    },
    Impl {
        type_path: String,
        trait_path: String,
        impl_info: ImplInfo,
    },
    Meta {
        source_hash: String,
        created_at: String,
        item_count: usize,
    },
}
```

### Cache Location

`~/.cache/rydshift/db/` (RocksDB files)

### Usage Example

```rust
// Open DB for project
let db = RydshiftDb::open_default(&project_path)?;

// Store a symbol
let symbol = SymbolInfo::Struct {
    name: "Vec".to_string(),
    kind: StructKind::Plain,
    fields: vec![],
    generics: vec![GenericParamDef { name: "T".into(), bounds: vec![] }],
    inherent_methods: HashMap::new(),
    implemented_traits: HashMap::new(),
};
db.store_symbol("std", "vec_id", "std::vec::Vec", "Vec", &symbol)?;

// Query symbols
let symbol = db.get_symbol_by_path("std", "std::vec::Vec")?;
let impls = db.get_impls_for_type("std", "Vec")?;

// Works for any crate
db.store_symbol("mycrate", "foo_id", "mycrate::Foo", "Foo", &symbol)?;
```

### Key Type Mappings

| Old (RegistryItem) | New (SymbolInfo) |
|--------------------|------------------|
| `StructDef` | `SymbolInfo::Struct` |
| `EnumDef` | `SymbolInfo::Enum` |
| `TraitDef` | `SymbolInfo::Trait` |
| `FunctionDef` | `SymbolInfo::Function` |
| `TypeAliasDef` | `SymbolInfo::TypeAlias` |
| `ConstantDef` | `SymbolInfo::Constant` |
| `ModuleDef` | `SymbolInfo::Module` |
| `TypeRef` | `ResolvedType` |

---

## Phase 8: Integration of Unused Code ✅ COMPLETE

This phase resolved all clippy "never used" warnings by wiring unused code into active code paths.

### 8.1 Registry Type Resolution Integration ✅ COMPLETE

- [x] Wired `type_implements_trait_in_db()` via `types_implement_trait()` in `expr_binary.rs`
- [x] Wired `resolve_concrete_associated_type()` via `resolve_trait_output_type()` in `expr_binary.rs`
- [x] Wired `build_generic_bindings_for_trait()` in `expr_for.rs`
- [x] Wired external impl methods via `load_crate()` calls in stdlib initialization

**Files changed:** `semantic/analyze/expr/expr_binary.rs`, `semantic/analyze/expr/expr_for.rs`, `registry/symbol.rs`

---

### 8.2 SymbolInfo Query Methods ✅ COMPLETE

- [x] Wired `name()` in call expression error messages
- [x] Wired `is_type()` in `resolve_from_registry()`
- [x] Wired `is_callable()` in call expression analysis
- [x] Wired `as_function()` in `find_inherent_method()`
- [x] Wired `get_inherent_method()` in method resolution

**Files changed:** `semantic/analyze/expr/expr_call/mod.rs`, `semantic/analyze/resolve_type.rs`, `semantic/analyze/expr/expr_call/method/resolution.rs`

---

### 8.3 Codegen Helpers ✅ COMPLETE

- [x] Removed superseded `comments()` and `make_jsdoc()` (replaced by `attach_jsdoc()`)
- [x] Removed superseded `with_generics()` (replaced by `with_generics_and_shim_tracker()`)
- [x] Wired `make_ok_result()` in `expr_enum.rs` for `Ok()` variant compilation

**Files changed:** `codegen/javascript/mod.rs`, `codegen/typescript/mod.rs`, `codegen/javascript/types.rs`, `codegen/typescript/types.rs`, `codegen/javascript/expressions/expr_enum.rs`, `codegen/typescript/expressions/expr_enum.rs`, `codegen/javascript/statements.rs`, `codegen/typescript/statements.rs`

---

### 8.4 Shim Types Integration ✅ COMPLETE

ShimType and JsMethod variants are now used for shim tracking:

- [x] **Option shim emission** - Track and emit imports for Option type usage (Phase 9.1)
- [x] **Result shim emission** - Track and emit imports for Result type usage (Phase 9.1)
- [x] **Ordering shim** - For comparison operations returning Ordering (Phase 10.1)
- [x] **Arithmetic operator shims** - Add, Sub, Mul, Div, Rem, BitAnd, BitOr, BitXor, Shl, Shr (Phase 10.2)
- [x] **Entry API translation** - HashMap entry(), or_insert(), etc. (Phase 9.1)
- [x] **VecDeque method translation** - `push_front()` → `pushFront()`, etc. (Phase 9.2)
- [x] **Set method translation** - `contains()` for sets, `insert()` for sets (Phase 9.3)
- [x] **Map method translation** - `contains_key()` → `containsKey()`, `insert()` (Phase 9.3)
- [ ] **Unary operator shims** - Neg, Not (future work)

**Files changed:** `codegen/shared.rs`

---

### 8.5 Config/Expand Utilities ✅ COMPLETE

- [x] Removed duplicate `from_extension()` - now uses `config::OutputFormat::from_extension()`
- [x] Wired `is_cargo_expand_available()` in main.rs before expansion
- [x] Wired `get_crate_name()` for diagnostic output
- [x] Added `#[allow(dead_code)]` to `timeout` field (reserved for future async implementation)

**Files changed:** `main.rs`, `expand/mod.rs`, `expand/cargo.rs`

---

### 8.6 Error Handling ✅ COMPLETE

- [x] Wired `RegistryError::InvalidFormat` in rustdoc JSON parsing with format version validation
- [x] Wired `project_name()` getter in error messages (`store_symbol()`, `module_needs_rebuild()`)
- [x] Wired `hash_file()` via `module_needs_rebuild_from_file()` convenience method
- [x] Wired `module_needs_rebuild()` in `StdlibRegistry::load_to_db()` for cache checking

**Files changed:** `registry/parser.rs`, `registry/db.rs`, `registry/stdlib.rs`

---

### Success Criteria ✅

- [x] All clippy "never used" warnings resolved (0 dead code warnings)
- [x] All tests pass
- [x] Code quality warnings remain (type_complexity, only_used_in_recursion) - these are style suggestions

---

## Phase 9: Shim Library Integration ✅ COMPLETE

Implemented shim library integration, collection method translation, and async expansion timeout.

### 9.1 Shim Library Integration ✅ COMPLETE

The `@mirror/typescript` shim library provides JavaScript implementations for Rust types.

- [x] **Option shim** - Mark Option shim used when Option<T> type is compiled
- [x] **Result shim** - Mark Result shim used when Result<T, E> type is compiled
- [x] **Ordering shim** - Mark Ordering shim used when .cmp() method is called (implemented in Phase 10.1)
- [x] **Arithmetic trait shims** - For custom operator implementations (implemented in Phase 10.2):
  - Add, Sub, Mul, Div, Rem for arithmetic
  - BitAnd, BitOr, BitXor, Shl, Shr for bitwise
  - [ ] Neg, Not for unary (future work)
- [x] **Entry API shims** - HashMap entry API translation (entry, or_insert, or_insert_with)

**Files changed:** `codegen/shared.rs`, `codegen/javascript/types.rs`, `codegen/typescript/types.rs`,
`codegen/javascript/expressions/expr_method.rs`, `codegen/typescript/expressions/expr_method.rs`

### 9.2 VecDeque Translation ✅ COMPLETE

VecDeque methods translate to shim methods with proper shim tracking:

- [x] `push_front(val)` → `pushFront(val)` (shim method, marks VecDeque shim)
- [x] `push_back(val)` → `pushBack(val)` (shim method, marks VecDeque shim)
- [x] `pop_front()` → `popFront() ?? null` (shim method, marks VecDeque shim)
- [x] `pop_back()` → `popBack() ?? null` (shim method, marks VecDeque shim)

**Files changed:** `codegen/javascript/expressions/expr_method.rs`, `codegen/typescript/expressions/expr_method.rs`

### 9.3 Set/Map Method Translation ✅ COMPLETE

Collection methods for HashSet and HashMap with shim tracking:

- [x] `set.contains(&val)` → `set.contains(val)` (shim method for sets, includes() for strings)
- [x] `set.insert(val)` → `set.insert(val)` (shim method, marks HashSet shim)
- [x] `map.contains_key(&key)` → `map.containsKey(key)` (shim method, marks HashMap shim)
- [x] `map.insert(key, val)` → `map.insert(key, val)` (shim method, marks HashMap shim)
- [x] `map.get(&key)` → `map.get(key) ?? null` (already working)

**Files changed:** `codegen/shared.rs`, `codegen/javascript/expressions/expr_method.rs`, `codegen/typescript/expressions/expr_method.rs`

### 9.4 Async Expansion Timeout ✅ COMPLETE

The `timeout` field in `ExpansionConfig` now enforces a timeout on cargo expand:

- [x] Added tokio dependency with process, time, rt features
- [x] Implemented `expand_source_async()` with `tokio::time::timeout()`
- [x] Added `ExpansionError::Timeout` variant for timeout errors

**Files changed:** `Cargo.toml`, `expand/mod.rs`, `expand/error.rs`

---

## Phase 10: Ordering and Arithmetic Trait Shims ✅ COMPLETE

Implemented Ordering shim for comparison operations and arithmetic trait shims for custom operators.

### 10.1 Ordering Shim ✅ COMPLETE

- [x] Added `Cmp` and `PartialCmp` to `CustomMethod` enum
- [x] Detect `.cmp()` method calls and mark Ordering shim as used
- [x] Generate `Math.sign(a - b)` for primitive type comparisons
- [x] Generate `.cmp(other)` method calls for custom types

**Files changed:** `codegen/shared.rs`, `codegen/javascript/expressions/expr_method.rs`, `codegen/typescript/expressions/expr_method.rs`

### 10.2 Arithmetic Trait Shims ✅ COMPLETE

- [x] Generalized `get_add_bounded_generic_name` → `get_trait_bounded_generic_name` for any trait
- [x] Added `get_op_trait_info` helper mapping operators to (trait_name, method_name, ShimType)
- [x] Extended delegate pattern to handle all arithmetic/bitwise operators:
  - Add, Sub, Mul, Div, Rem (arithmetic)
  - BitAnd, BitOr, BitXor, Shl, Shr (bitwise)
- [x] Mark appropriate shim types when delegates are used

**Files changed:** `codegen/javascript/expressions/expr_binary.rs`, `codegen/typescript/expressions/expr_binary.rs`
