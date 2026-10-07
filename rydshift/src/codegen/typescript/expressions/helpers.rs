use super::TsCodegen;
use crate::registry::{ResolvedType, SymbolInfo};

impl<'a> TsCodegen<'a> {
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
}
