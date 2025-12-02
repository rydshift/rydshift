use crate::semantic::{NamedType, PrimitiveType, ResolvedType, SemanticAnalyzer, SymbolInfo};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn resolve_type(&mut self, ty: &syn::Type) -> ResolvedType<'id> {
        match ty {
            syn::Type::Path(type_path) => self.resolve_type_path(type_path),
            syn::Type::Tuple(tuple) => {
                let elements = tuple
                    .elems
                    .iter()
                    .map(|elem| self.resolve_type(elem))
                    .collect();
                ResolvedType::Tuple(elements)
            }
            syn::Type::Reference(type_ref) => {
                let inner = self.resolve_type(&type_ref.elem);
                // For now, we largely ignore lifetimes in the IR, but we could capture them
                ResolvedType::Reference(crate::semantic::ReferenceType {
                    element_type: Box::new(inner),
                    is_mutable: type_ref.mutability.is_some(),
                    lifetime: type_ref.lifetime.as_ref().map(|l| l.ident.to_string()),
                })
            }
            syn::Type::Array(array) => {
                let inner = self.resolve_type(&array.elem);
                // Length resolution is complex (requires const eval).
                // For now, we'll mark it as 0 or parse if literal.
                let length = if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(i), .. }) = &array.len {
                     i.base10_parse().unwrap_or(0)
                } else {
                    0 // TODO: proper const eval
                };
                ResolvedType::Array {
                    element_type: Box::new(inner),
                    length,
                }
            }
            // Slice, Ptr, BareFn, Never, etc.
            _ => ResolvedType::Unknown,
        }
    }

    fn resolve_type_path(&mut self, type_path: &syn::TypePath) -> ResolvedType<'id> {
        // Handle primitives
        if let Some(ident) = type_path.path.get_ident() {
            let name = ident.to_string();
            match name.as_str() {
                "bool" => return ResolvedType::Primitive(PrimitiveType::Bool),
                "char" => return ResolvedType::Primitive(PrimitiveType::Char),
                "str" | "String" => return ResolvedType::Primitive(PrimitiveType::String),
                "u8" | "u16" | "u32" | "usize" | "i8" | "i16" | "i32" | "isize" | "f32" | "f64" => {
                    return ResolvedType::Primitive(PrimitiveType::Number)
                }
                "u64" | "u128" | "i64" | "i128" => {
                    return ResolvedType::Primitive(PrimitiveType::BigInt)
                }
                _ => {}
            }
        }

        // Resolve against symbol table
        let name = type_path.path.segments.last().unwrap().ident.to_string();

        if let Some(id) = self.current_scope.resolve(&name, &self.generic_context_stack)
            && let Some(info) = self.module.symbol_table.get(id) {
                match info {
                    SymbolInfo::Struct { name: struct_name, .. }
                    | SymbolInfo::Enum { name: struct_name, .. } => {
                        return ResolvedType::Named(NamedType {
                            name: struct_name.clone(),
                            id,
                            token: self.module.id,
                        });
                    }
                    SymbolInfo::GenericParam { .. } => {
                        return ResolvedType::Unknown;
                    }
                    _ => return ResolvedType::Unknown,
                }
            }

        ResolvedType::Unknown
    }
}
