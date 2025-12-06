use super::JsCodegen;
use crate::registry::{ResolvedType, SymbolInfo};

impl<'a> JsCodegen<'a> {
    /// Check if a type is primitive or a reference to a primitive
    /// These types don't need object spread when dereferencing
    pub(crate) fn is_primitive_or_reference(ty: &ResolvedType) -> bool {
        match ty {
            ResolvedType::Primitive(_) => true,
            ResolvedType::Unit => true,
            ResolvedType::Never => true,
            ResolvedType::Unknown => true,
            ResolvedType::Reference(ref_ty) => {
                Self::is_primitive_or_reference(&ref_ty.element_type)
            }
            ResolvedType::Slice(_) => true, // Slices are just arrays in JS
            ResolvedType::Array { .. } => true, // Arrays are reference types in JS
            ResolvedType::Tuple(_) => true, // Tuples are arrays in JS
            ResolvedType::Generic(g) => {
                // Check if base is Option/Result which are primitives in our representation
                matches!(g.base.name.as_str(), "Option" | "Result")
            }
            _ => false, // Named types (structs) may need object spread
        }
    }

    /// Get the user-defined type name from a resolved type (if it's a struct or enum)
    pub(crate) fn get_user_defined_type_name(ty: &ResolvedType) -> Option<String> {
        match ty {
            ResolvedType::Named(named) => Some(named.name.clone()),
            ResolvedType::Reference(ref_ty) => {
                Self::get_user_defined_type_name(&ref_ty.element_type)
            }
            _ => None,
        }
    }

    /// Check if a method is a user-defined method on a struct/enum
    pub(crate) fn is_user_defined_method(&self, type_name: &str, method_name: &str) -> bool {
        // Check if there's a function with owner_type matching this type
        for (_, info) in self.module.symbol_table.iter() {
            if let SymbolInfo::Function {
                name,
                owner_type: Some(owner),
                ..
            } = info
                && owner == type_name
                && name == method_name
            {
                return true;
            }
        }
        false
    }

    /// Find the owner type for a method by looking it up in the symbol table
    pub(crate) fn find_method_owner_type(&self, method_name: &str) -> Option<String> {
        for (_, info) in self.module.symbol_table.iter() {
            if let SymbolInfo::Function {
                name,
                owner_type: Some(owner),
                ..
            } = info
                && name == method_name
            {
                return Some(owner.clone());
            }
        }
        None
    }
}
