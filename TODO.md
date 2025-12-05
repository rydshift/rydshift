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

### Phase 4: Update Rustdoc Parser ⬚ PENDING

Parse rustdoc JSON directly to `SymbolInfo` (no intermediate `RegistryItem`).

**File:** `src/registry/convert.rs`

- [ ] Create `fn rustdoc_to_symbol_info(raw_item: &RawItem) -> Option<SymbolInfo>`
- [ ] Convert rustdoc types directly to `ResolvedType`
- [ ] Handle struct kinds (Unit/Tuple/Plain)
- [ ] Parse supertraits for traits
- [ ] Parse constants

---

### Phase 5: Wire RydshiftDb into ProjectContext ⬚ PENDING

Add DB field to `ProjectContext` and implement crate loading.

**File:** `src/semantic/context.rs`

- [ ] Add `db: Option<Arc<RydshiftDb>>` field to `ProjectContext`
- [ ] Implement `load_crate(crate_name: &str)`:
  ```rust
  pub fn load_crate(&mut self, crate_name: &str) -> Result<(), Error> {
      let db = self.db.as_ref().ok_or(...)?;
      let symbols = db.get_all_symbols(crate_name)?;

      for (path, symbol) in symbols {
          let parts: Vec<&str> = path.split("::").collect();
          let module = self.get_or_create_module(&parts[..parts.len()-1]);
          let id = module.symbol_table.add(symbol);
          let name = parts.last().unwrap();
          module.scope_tree.define(ScopeId::ROOT, name.to_string(), id);
      }
      Ok(())
  }
  ```
- [ ] Auto-load `std` and `core` on project initialization

---

### Phase 6: Update Resolution System ⬚ PENDING

All resolution goes through module hierarchy - no special registry fallback.

**Files:** `src/semantic/analyze/*.rs`

- [ ] Remove all `self.project.registry.as_ref()?.method()` patterns
- [ ] Resolution chain: Local scope → Imports → Module globals → Cross-module lookup
- [ ] Path resolution: `std::vec::Vec` → `modules["std"]["vec"]` → scope lookup

**Query sites to migrate:**

| File | Current | New |
|------|---------|-----|
| `semantic/mod.rs` | `registry.get_by_name()` | module scope lookup |
| `resolve_type.rs` | `registry.get_trait()` | module lookup |
| `expr_path.rs` | `registry.get_by_path()` | cross-module resolve |
| `expr_call/mod.rs` | `registry.get_function()` | module lookup |
| `method/resolution.rs` | `registry.find_method()` | impl lookup via module |
| `expr_for.rs` | `registry.get_trait_impl()` | `db.get_impl()` |
| `helpers.rs` | `registry.get_trait_impl()` | `db.get_impl()` |

---

### Phase 7: Cleanup ⬚ PENDING

Remove old registry code and rename directory.

- [ ] Remove `TypeRegistry` struct entirely
- [ ] Remove `RegistryItem` and related types from `registry/types.rs`
- [ ] Remove `registry: Option<TypeRegistry>` from `ProjectContext`
- [ ] Rename `src/registry/` → `src/crates/`
- [ ] Update all imports

---

## Testing

- [ ] Existing parity tests pass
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
