use super::JsCodegen;
use crate::semantic::{ResolvedType, SymbolInfo};

impl<'a, 'id> JsCodegen<'a, 'id> {
    /// Get the user-defined type name from a resolved type (if it's a struct or enum)
    pub(crate) fn get_user_defined_type_name(&self, ty: &ResolvedType<'id>) -> Option<String> {
        match ty {
            ResolvedType::Named(named) => Some(named.name.clone()),
            ResolvedType::Reference(ref_ty) => {
                self.get_user_defined_type_name(&ref_ty.element_type)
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
