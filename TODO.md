# TODO: Rustdoc JSON Type Registry

Design and implementation plan for building a type registry from rustdoc JSON output.

## Overview

The type registry provides the semantic analyzer with complete type information for all dependencies, extracted from `cargo doc --output-format json`. This eliminates the need to parse and analyze dependency source code directly.

## Phase 1: Understanding Rustdoc JSON

### 1.1 Generate Sample Output

```bash
# Generate rustdoc JSON for a crate
cargo +nightly doc --output-format json

# Output location
target/doc/<crate_name>.json
```

### 1.2 Document Structure

```
rustdoc JSON structure:
├── root                    # Crate root item ID
├── crate_version          # Version string
├── includes_private       # Whether private items included
├── index                  # Map<ItemId, Item> - ALL items
├── paths                  # Map<ItemId, ItemSummary> - path info
├── external_crates        # Map<CrateId, ExternalCrate>
└── format_version         # JSON format version
```

### 1.3 Item Types to Extract

| Item Kind | Registry Use |
|-----------|--------------|
| `struct` | Field types, generics, where clauses |
| `enum` | Variants, variant fields |
| `trait` | Method signatures, associated types, supertraits |
| `impl` | Trait implementations, inherent methods |
| `function` | Standalone function signatures |
| `type_alias` | Type alias targets |
| `constant` | Const values and types |
| `static` | Static variable types |
| `module` | Module hierarchy |

### 1.4 Key Fields Per Item

```rust
// Struct example from rustdoc JSON
{
  "id": "0:123:456",
  "name": "Vector3",
  "kind": "struct",
  "inner": {
    "kind": "plain",
    "generics": {
      "params": [{ "name": "T", "kind": { "type": { "bounds": [...] } } }],
      "where_predicates": [...]
    },
    "fields": ["0:124:456", "0:125:456", "0:126:456"],  // Field item IDs
    "impls": ["0:200:456", "0:201:456"]  // Impl block IDs
  }
}
```

---

## Phase 2: Registry Data Structures

### 2.1 Core Types

```rust
// rydshift/src/registry/mod.rs

use std::collections::HashMap;

/// Unique identifier for items (matches rustdoc format)
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct ItemId(pub String);

/// The main type registry
pub struct TypeRegistry {
    /// All registered types by their rustdoc ID
    items: HashMap<ItemId, RegistryItem>,

    /// Lookup by fully qualified path (e.g., "nalgebra::Vector3")
    by_path: HashMap<String, ItemId>,

    /// Crate name to root module ID
    crates: HashMap<String, ItemId>,

    /// Trait implementations: (type_id, trait_id) -> impl_id
    trait_impls: HashMap<(ItemId, ItemId), ItemId>,
}

/// A registered item with resolved type information
pub enum RegistryItem {
    Struct(StructDef),
    Enum(EnumDef),
    Trait(TraitDef),
    Function(FunctionDef),
    TypeAlias(TypeAliasDef),
    Module(ModuleDef),
    Impl(ImplDef),
}
```

### 2.2 Struct Definition

```rust
pub struct StructDef {
    pub name: String,
    pub path: Vec<String>,              // ["nalgebra", "base", "Vector3"]
    pub generics: Generics,
    pub fields: Vec<FieldDef>,
    pub visibility: Visibility,
    pub docs: Option<String>,
}

pub struct FieldDef {
    pub name: Option<String>,           // None for tuple structs
    pub index: usize,                   // Position for tuple structs
    pub ty: TypeRef,
    pub visibility: Visibility,
}
```

### 2.3 Enum Definition

```rust
pub struct EnumDef {
    pub name: String,
    pub path: Vec<String>,
    pub generics: Generics,
    pub variants: Vec<VariantDef>,
    pub visibility: Visibility,
}

pub struct VariantDef {
    pub name: String,
    pub kind: VariantKind,
}

pub enum VariantKind {
    Unit,
    Tuple(Vec<TypeRef>),
    Struct(Vec<FieldDef>),
}
```

### 2.4 Trait Definition

```rust
pub struct TraitDef {
    pub name: String,
    pub path: Vec<String>,
    pub generics: Generics,
    pub supertraits: Vec<TypeRef>,
    pub methods: Vec<MethodSig>,
    pub associated_types: Vec<AssociatedType>,
    pub associated_consts: Vec<AssociatedConst>,
}

pub struct MethodSig {
    pub name: String,
    pub generics: Generics,
    pub inputs: Vec<(String, TypeRef)>,  // (param_name, param_type)
    pub output: TypeRef,
    pub has_self: bool,
    pub self_kind: SelfKind,             // &self, &mut self, self, etc.
}

pub enum SelfKind {
    Value,
    Ref,
    RefMut,
    None,  // Static method
}
```

### 2.5 Type References

```rust
/// Reference to a type (may be generic, primitive, or named)
pub enum TypeRef {
    /// Primitive types
    Primitive(PrimitiveType),

    /// Named type with optional generic args
    Named {
        id: ItemId,
        path: Vec<String>,
        args: Vec<TypeRef>,
    },

    /// Generic parameter (e.g., T)
    Generic(String),

    /// Reference type
    Ref {
        mutable: bool,
        lifetime: Option<String>,
        inner: Box<TypeRef>,
    },

    /// Tuple
    Tuple(Vec<TypeRef>),

    /// Slice [T]
    Slice(Box<TypeRef>),

    /// Array [T; N]
    Array {
        inner: Box<TypeRef>,
        len: usize,
    },

    /// Function pointer fn(A, B) -> C
    FnPointer {
        inputs: Vec<TypeRef>,
        output: Box<TypeRef>,
    },

    /// Associated type <T as Trait>::Type
    AssociatedType {
        self_ty: Box<TypeRef>,
        trait_: Box<TypeRef>,
        name: String,
    },

    /// impl Trait
    ImplTrait(Vec<TypeRef>),

    /// dyn Trait
    DynTrait(Vec<TypeRef>),

    /// Never type !
    Never,

    /// Unit ()
    Unit,
}

pub enum PrimitiveType {
    Bool,
    Char,
    Str,
    U8, U16, U32, U64, U128, Usize,
    I8, I16, I32, I64, I128, Isize,
    F32, F64,
}
```

### 2.6 Generics

```rust
pub struct Generics {
    pub params: Vec<GenericParam>,
    pub where_clauses: Vec<WherePredicate>,
}

pub struct GenericParam {
    pub name: String,
    pub kind: GenericParamKind,
}

pub enum GenericParamKind {
    Type { bounds: Vec<TypeRef> },
    Lifetime,
    Const { ty: TypeRef },
}

pub struct WherePredicate {
    pub ty: TypeRef,
    pub bounds: Vec<TypeRef>,
}
```

### 2.7 Impl Definition

```rust
pub struct ImplDef {
    pub generics: Generics,
    pub self_ty: TypeRef,
    pub trait_: Option<TypeRef>,         // None for inherent impls
    pub methods: Vec<ItemId>,
    pub associated_types: Vec<(String, TypeRef)>,
    pub negative: bool,                  // impl !Trait for Type
}
```

---

## Phase 3: JSON Parsing

### 3.1 Create Parser Module

```rust
// rydshift/src/registry/parser.rs

use serde::Deserialize;
use std::path::Path;

/// Raw rustdoc JSON structure (matches the JSON exactly)
#[derive(Deserialize)]
pub struct RustdocJson {
    pub root: String,
    pub crate_version: Option<String>,
    pub includes_private: bool,
    pub index: HashMap<String, RawItem>,
    pub paths: HashMap<String, ItemPath>,
    pub external_crates: HashMap<String, ExternalCrate>,
    pub format_version: u32,
}

#[derive(Deserialize)]
pub struct RawItem {
    pub id: String,
    pub crate_id: u32,
    pub name: Option<String>,
    pub span: Option<Span>,
    pub visibility: String,
    pub docs: Option<String>,
    pub attrs: Vec<String>,
    pub inner: RawItemKind,
}

// ... more raw types matching rustdoc JSON

impl RustdocJson {
    pub fn from_file(path: &Path) -> Result<Self, Error> {
        let file = std::fs::File::open(path)?;
        let reader = std::io::BufReader::new(file);
        serde_json::from_reader(reader).map_err(Into::into)
    }
}
```

### 3.2 Conversion to Registry Types

```rust
// rydshift/src/registry/convert.rs

impl TypeRegistry {
    pub fn from_rustdoc(json: RustdocJson) -> Result<Self, Error> {
        let mut registry = Self::new();

        // First pass: register all items by ID
        for (id, raw_item) in &json.index {
            let item_id = ItemId(id.clone());
            if let Some(item) = convert_item(raw_item, &json)? {
                registry.items.insert(item_id, item);
            }
        }

        // Second pass: resolve cross-references
        registry.resolve_references(&json)?;

        // Build lookup indices
        registry.build_path_index(&json)?;
        registry.build_impl_index()?;

        Ok(registry)
    }
}

fn convert_item(raw: &RawItem, json: &RustdocJson) -> Result<Option<RegistryItem>, Error> {
    match &raw.inner {
        RawItemKind::Struct(s) => Ok(Some(convert_struct(raw, s, json)?)),
        RawItemKind::Enum(e) => Ok(Some(convert_enum(raw, e, json)?)),
        RawItemKind::Trait(t) => Ok(Some(convert_trait(raw, t, json)?)),
        RawItemKind::Impl(i) => Ok(Some(convert_impl(raw, i, json)?)),
        RawItemKind::Function(f) => Ok(Some(convert_function(raw, f, json)?)),
        // ... other kinds
        _ => Ok(None),  // Skip unsupported items
    }
}
```

---

## Phase 4: Registry API

### 4.1 Query Interface

```rust
// rydshift/src/registry/query.rs

impl TypeRegistry {
    /// Lookup by fully qualified path
    pub fn get_by_path(&self, path: &str) -> Option<&RegistryItem> {
        self.by_path.get(path).and_then(|id| self.items.get(id))
    }

    /// Get struct definition
    pub fn get_struct(&self, id: &ItemId) -> Option<&StructDef> {
        match self.items.get(id)? {
            RegistryItem::Struct(s) => Some(s),
            _ => None,
        }
    }

    /// Get all methods for a type (inherent + trait)
    pub fn get_methods(&self, type_id: &ItemId) -> Vec<&MethodSig> {
        let mut methods = Vec::new();

        // Inherent methods
        for (id, item) in &self.items {
            if let RegistryItem::Impl(impl_def) = item {
                if impl_def.trait_.is_none() && self.type_matches(&impl_def.self_ty, type_id) {
                    for method_id in &impl_def.methods {
                        if let Some(RegistryItem::Function(f)) = self.items.get(method_id) {
                            methods.push(&f.sig);
                        }
                    }
                }
            }
        }

        // Trait methods
        for ((tid, trait_id), impl_id) in &self.trait_impls {
            if tid == type_id {
                if let Some(RegistryItem::Trait(t)) = self.items.get(trait_id) {
                    methods.extend(t.methods.iter());
                }
            }
        }

        methods
    }

    /// Check if type implements trait
    pub fn implements_trait(&self, type_id: &ItemId, trait_id: &ItemId) -> bool {
        self.trait_impls.contains_key(&(type_id.clone(), trait_id.clone()))
    }

    /// Get trait implementation details
    pub fn get_trait_impl(&self, type_id: &ItemId, trait_id: &ItemId) -> Option<&ImplDef> {
        let impl_id = self.trait_impls.get(&(type_id.clone(), trait_id.clone()))?;
        match self.items.get(impl_id)? {
            RegistryItem::Impl(i) => Some(i),
            _ => None,
        }
    }

    /// Resolve associated type
    pub fn resolve_associated_type(
        &self,
        type_id: &ItemId,
        trait_id: &ItemId,
        assoc_name: &str
    ) -> Option<&TypeRef> {
        let impl_def = self.get_trait_impl(type_id, trait_id)?;
        impl_def.associated_types.iter()
            .find(|(name, _)| name == assoc_name)
            .map(|(_, ty)| ty)
    }
}
```

### 4.2 Type Resolution Helpers

```rust
impl TypeRegistry {
    /// Resolve a TypeRef to its concrete definition
    pub fn resolve_type(&self, ty: &TypeRef) -> Option<&RegistryItem> {
        match ty {
            TypeRef::Named { id, .. } => self.items.get(id),
            _ => None,
        }
    }

    /// Check if two types are compatible
    pub fn types_compatible(&self, a: &TypeRef, b: &TypeRef) -> bool {
        match (a, b) {
            (TypeRef::Primitive(pa), TypeRef::Primitive(pb)) => pa == pb,
            (TypeRef::Named { id: ida, args: argsa, .. },
             TypeRef::Named { id: idb, args: argsb, .. }) => {
                ida == idb && argsa.len() == argsb.len() &&
                argsa.iter().zip(argsb.iter()).all(|(a, b)| self.types_compatible(a, b))
            }
            (TypeRef::Generic(_), _) | (_, TypeRef::Generic(_)) => true,  // Generics match anything
            (TypeRef::Ref { inner: a, .. }, TypeRef::Ref { inner: b, .. }) => {
                self.types_compatible(a, b)
            }
            (TypeRef::Tuple(a), TypeRef::Tuple(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| self.types_compatible(a, b))
            }
            _ => false,
        }
    }
}
```

---

## Phase 5: Integration with Semantic Analyzer

### 5.1 Add Registry to SemanticAnalyzer

```rust
// rydshift/src/semantic/mod.rs

pub struct SemanticAnalyzer<'a, 'id> {
    pub(super) module: &'a mut Module<'id>,
    pub(super) current_scope: Scope,
    // ... existing fields

    /// Type registry from rustdoc JSON (for dependency types)
    pub(super) registry: Option<&'a TypeRegistry>,
}

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub fn with_registry(mut self, registry: &'a TypeRegistry) -> Self {
        self.registry = Some(registry);
        self
    }
}
```

### 5.2 Use Registry in Type Resolution

```rust
// rydshift/src/semantic/analyze/resolve_type.rs

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    fn resolve_type_path(&mut self, path: &syn::Path) -> ResolvedType<'id> {
        let path_str = path_to_string(path);

        // First, try local symbol table
        if let Some(id) = self.current_scope.resolve(&path_str, &self.generic_context_stack) {
            return self.resolve_from_symbol(id);
        }

        // Then, try the type registry (for dependencies)
        if let Some(registry) = &self.registry {
            if let Some(item) = registry.get_by_path(&path_str) {
                return self.resolve_from_registry(item, path);
            }
        }

        // Fallback to unknown
        ResolvedType::Unknown
    }

    fn resolve_from_registry(&mut self, item: &RegistryItem, path: &syn::Path) -> ResolvedType<'id> {
        match item {
            RegistryItem::Struct(s) => {
                let id = self.module.symbol_table.add_external_struct(s);
                ResolvedType::Named(NamedType {
                    id,
                    name: s.name.clone(),
                    generic_args: self.extract_generic_args(path),
                })
            }
            RegistryItem::Enum(e) => {
                let id = self.module.symbol_table.add_external_enum(e);
                ResolvedType::Named(NamedType {
                    id,
                    name: e.name.clone(),
                    generic_args: self.extract_generic_args(path),
                })
            }
            // ... other cases
            _ => ResolvedType::Unknown,
        }
    }
}
```

### 5.3 Use Registry in Method Resolution

```rust
// rydshift/src/semantic/analyze/expr/expr_call/method/resolution.rs

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    fn resolve_method_call(
        &mut self,
        receiver_type: &ResolvedType<'id>,
        method_name: &str,
    ) -> Option<(Vec<ResolvedType<'id>>, ResolvedType<'id>)> {
        // First try local symbol table
        if let Some(result) = self.find_local_method(receiver_type, method_name) {
            return Some(result);
        }

        // Then try registry
        if let Some(registry) = &self.registry {
            if let Some(type_id) = self.get_registry_type_id(receiver_type) {
                let methods = registry.get_methods(&type_id);
                for method in methods {
                    if method.name == method_name {
                        return Some(self.convert_method_sig(method));
                    }
                }
            }
        }

        None
    }
}
```

---

## Phase 6: Caching and Performance

### 6.1 Registry Caching

```rust
// rydshift/src/registry/cache.rs

use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub struct RegistryCache {
    cache_dir: PathBuf,
}

impl RegistryCache {
    pub fn new(cache_dir: PathBuf) -> Self {
        std::fs::create_dir_all(&cache_dir).ok();
        Self { cache_dir }
    }

    /// Get cached registry or build from rustdoc JSON
    pub fn get_or_build(&self, crate_name: &str, json_path: &Path) -> Result<TypeRegistry, Error> {
        let cache_path = self.cache_path(crate_name);
        let json_mtime = std::fs::metadata(json_path)?.modified()?;

        // Check if cache is valid
        if let Ok(cached) = self.load_cache(&cache_path, json_mtime) {
            return Ok(cached);
        }

        // Build and cache
        let json = RustdocJson::from_file(json_path)?;
        let registry = TypeRegistry::from_rustdoc(json)?;
        self.save_cache(&cache_path, &registry)?;

        Ok(registry)
    }

    fn cache_path(&self, crate_name: &str) -> PathBuf {
        self.cache_dir.join(format!("{}.registry", crate_name))
    }
}
```

### 6.2 Lazy Loading

```rust
// Only load registry for crates that are actually used
pub struct LazyRegistry {
    crates: HashMap<String, PathBuf>,  // crate_name -> json_path
    loaded: HashMap<String, TypeRegistry>,
    cache: RegistryCache,
}

impl LazyRegistry {
    pub fn get(&mut self, crate_name: &str) -> Option<&TypeRegistry> {
        if !self.loaded.contains_key(crate_name) {
            if let Some(path) = self.crates.get(crate_name) {
                if let Ok(registry) = self.cache.get_or_build(crate_name, path) {
                    self.loaded.insert(crate_name.to_string(), registry);
                }
            }
        }
        self.loaded.get(crate_name)
    }
}
```

---

## Phase 7: Testing

### 7.1 Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_struct() {
        let json = r#"{
            "root": "0:0:0",
            "index": {
                "0:1:0": {
                    "id": "0:1:0",
                    "name": "Point",
                    "inner": { "kind": "struct", ... }
                }
            },
            ...
        }"#;

        let rustdoc: RustdocJson = serde_json::from_str(json).unwrap();
        let registry = TypeRegistry::from_rustdoc(rustdoc).unwrap();

        let point = registry.get_by_path("test::Point").unwrap();
        assert!(matches!(point, RegistryItem::Struct(_)));
    }

    #[test]
    fn test_method_lookup() {
        // ...
    }

    #[test]
    fn test_trait_impl_resolution() {
        // ...
    }
}
```

### 7.2 Integration Tests

```rust
#[test]
fn test_with_real_crate() {
    // Generate rustdoc JSON for a test crate
    let output = Command::new("cargo")
        .args(["+nightly", "doc", "--output-format", "json"])
        .current_dir("test-fixtures/sample-crate")
        .output()
        .unwrap();

    let json_path = Path::new("test-fixtures/sample-crate/target/doc/sample_crate.json");
    let json = RustdocJson::from_file(json_path).unwrap();
    let registry = TypeRegistry::from_rustdoc(json).unwrap();

    // Verify expected types are present
    assert!(registry.get_by_path("sample_crate::MyStruct").is_some());
    assert!(registry.get_by_path("sample_crate::MyTrait").is_some());
}
```

---

## Implementation Order

1. [ ] **Phase 1**: Generate and study rustdoc JSON samples
2. [ ] **Phase 2**: Define registry data structures
3. [ ] **Phase 3**: Implement JSON parsing with serde
4. [ ] **Phase 4**: Build query API
5. [ ] **Phase 5**: Integrate with semantic analyzer
6. [ ] **Phase 6**: Add caching layer
7. [ ] **Phase 7**: Write tests

## Open Questions

- [ ] How to handle re-exports (`pub use`)?
- [ ] How to handle conditional compilation (`#[cfg(...)]`)?
- [ ] How to handle private items that become visible through public APIs?
- [ ] Should we parse rustdoc JSON for std/core or hardcode those?
- [ ] How to handle generic associated types (GATs)?
- [ ] How to version the cache when rustdoc JSON format changes?

## Dependencies

```toml
# Add to Cargo.toml
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

## References

- [Rustdoc JSON RFC](https://rust-lang.github.io/rfcs/2963-rustdoc-json.html)
- [Rustdoc JSON types](https://doc.rust-lang.org/nightly/nightly-rustc/rustdoc_json_types/index.html)
- [Example rustdoc JSON output](https://github.com/rust-lang/rust/tree/master/tests/rustdoc-json)
