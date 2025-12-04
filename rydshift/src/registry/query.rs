//! Query API for the type registry.

#![allow(dead_code)]

use super::types::*;
use super::TypeRegistry;

impl TypeRegistry {
    /// Lookup by fully qualified path (e.g., "std::vec::Vec")
    pub fn get_by_path(&self, path: &str) -> Option<&RegistryItem> {
        self.by_path.get(path).and_then(|id| self.items.get(id))
    }

    /// Lookup by simple name (may return multiple matches)
    pub fn get_by_name(&self, name: &str) -> Vec<&RegistryItem> {
        self.by_simple_name
            .get(name)
            .map(|ids| ids.iter().filter_map(|id| self.items.get(id)).collect())
            .unwrap_or_default()
    }

    /// Get struct definition by path
    pub fn get_struct(&self, path: &str) -> Option<&StructDef> {
        match self.get_by_path(path)? {
            RegistryItem::Struct(s) => Some(s),
            _ => None,
        }
    }

    /// Get enum definition by path
    pub fn get_enum(&self, path: &str) -> Option<&EnumDef> {
        match self.get_by_path(path)? {
            RegistryItem::Enum(e) => Some(e),
            _ => None,
        }
    }

    /// Get trait definition by path
    pub fn get_trait(&self, path: &str) -> Option<&TraitDef> {
        match self.get_by_path(path)? {
            RegistryItem::Trait(t) => Some(t),
            _ => None,
        }
    }

    /// Get function definition by path
    pub fn get_function(&self, path: &str) -> Option<&FunctionDef> {
        match self.get_by_path(path)? {
            RegistryItem::Function(f) => Some(f),
            _ => None,
        }
    }

    /// Get type alias definition by path
    pub fn get_type_alias(&self, path: &str) -> Option<&TypeAliasDef> {
        match self.get_by_path(path)? {
            RegistryItem::TypeAlias(ta) => Some(ta),
            _ => None,
        }
    }

    /// Get all methods for a type (inherent + from implemented traits)
    pub fn get_methods(&self, type_path: &str) -> Vec<&MethodSig> {
        let mut methods = Vec::new();

        // Get inherent methods from impl blocks
        for item in self.items.values() {
            if let RegistryItem::Impl(impl_def) = item {
                // Only inherent impls (no trait)
                if impl_def.trait_.is_none() && self.type_matches_path(&impl_def.self_ty, type_path)
                {
                    methods.extend(impl_def.methods.iter());
                }
            }
        }

        // Get trait methods from implemented traits
        for ((ty_path, trait_path), _) in &self.trait_impls {
            if ty_path == type_path {
                if let Some(RegistryItem::Trait(t)) = self.get_by_path(trait_path) {
                    methods.extend(t.methods.iter());
                }
            }
        }

        methods
    }

    /// Find a specific method by name on a type
    pub fn find_method(&self, type_path: &str, method_name: &str) -> Option<&MethodSig> {
        self.get_methods(type_path)
            .into_iter()
            .find(|m| m.name == method_name)
    }

    /// Find a method by simple type name (tries multiple matches)
    pub fn find_method_by_name(&self, type_name: &str, method_name: &str) -> Option<&MethodSig> {
        // First try direct path lookup
        if let Some(method) = self.find_method(type_name, method_name) {
            return Some(method);
        }

        // Try looking up by simple name and checking each match
        for item in self.get_by_name(type_name) {
            let type_path = match item {
                RegistryItem::Struct(s) => s.path.join("::"),
                RegistryItem::Enum(e) => e.path.join("::"),
                _ => continue,
            };
            if let Some(method) = self.find_method(&type_path, method_name) {
                return Some(method);
            }
        }

        None
    }

    /// Check if a type implements a trait
    pub fn implements_trait(&self, type_path: &str, trait_path: &str) -> bool {
        self.trait_impls
            .contains_key(&(type_path.to_string(), trait_path.to_string()))
    }

    /// Get trait implementation details
    pub fn get_trait_impl(&self, type_path: &str, trait_path: &str) -> Option<&ImplInfo> {
        self.trait_impls
            .get(&(type_path.to_string(), trait_path.to_string()))
    }

    /// Resolve associated type for a trait impl
    pub fn resolve_associated_type(
        &self,
        type_path: &str,
        trait_path: &str,
        assoc_name: &str,
    ) -> Option<&TypeRef> {
        let impl_info = self.get_trait_impl(type_path, trait_path)?;
        impl_info.associated_types.get(assoc_name)
    }

    /// Get all impls for a type
    pub fn get_impls(&self, type_path: &str) -> Vec<&ImplDef> {
        self.items
            .values()
            .filter_map(|item| {
                if let RegistryItem::Impl(impl_def) = item {
                    if self.type_matches_path(&impl_def.self_ty, type_path) {
                        return Some(impl_def);
                    }
                }
                None
            })
            .collect()
    }

    /// Get all traits implemented by a type
    pub fn get_implemented_traits(&self, type_path: &str) -> Vec<&str> {
        self.trait_impls
            .keys()
            .filter_map(|(ty, trait_)| {
                if ty == type_path {
                    Some(trait_.as_str())
                } else {
                    None
                }
            })
            .collect()
    }

    /// Helper to check if a TypeRef matches a path
    fn type_matches_path(&self, ty: &TypeRef, path: &str) -> bool {
        match ty {
            TypeRef::Named {
                path: ty_path,
                ..
            } => {
                // Check full path match
                let full_path = ty_path.join("::");
                if full_path == path {
                    return true;
                }
                // Check simple name match
                if let Some(last) = ty_path.last() {
                    if last == path {
                        return true;
                    }
                }
                false
            }
            TypeRef::Primitive(p) => {
                let prim_name = match p {
                    PrimitiveTypeRef::Bool => "bool",
                    PrimitiveTypeRef::Char => "char",
                    PrimitiveTypeRef::Str => "str",
                    PrimitiveTypeRef::U8 => "u8",
                    PrimitiveTypeRef::U16 => "u16",
                    PrimitiveTypeRef::U32 => "u32",
                    PrimitiveTypeRef::U64 => "u64",
                    PrimitiveTypeRef::U128 => "u128",
                    PrimitiveTypeRef::Usize => "usize",
                    PrimitiveTypeRef::I8 => "i8",
                    PrimitiveTypeRef::I16 => "i16",
                    PrimitiveTypeRef::I32 => "i32",
                    PrimitiveTypeRef::I64 => "i64",
                    PrimitiveTypeRef::I128 => "i128",
                    PrimitiveTypeRef::Isize => "isize",
                    PrimitiveTypeRef::F32 => "f32",
                    PrimitiveTypeRef::F64 => "f64",
                };
                prim_name == path
            }
            _ => false,
        }
    }

    /// Get the number of items in the registry
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Check if the registry is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Iterate over all items
    pub fn iter(&self) -> impl Iterator<Item = (&ItemId, &RegistryItem)> {
        self.items.iter()
    }

    /// Get all registered crate names
    pub fn crate_names(&self) -> Vec<&str> {
        self.crates.keys().map(|s| s.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_registry() {
        let registry = TypeRegistry::new();
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
        assert!(registry.get_by_path("std::vec::Vec").is_none());
    }
}
