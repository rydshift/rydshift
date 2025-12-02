use crate::semantic::{
    PrimitiveType, ResolvedExpressionKind, ResolvedLiteral, ResolvedType, SemanticAnalyzer,
};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub fn analyze_expr_lit(
        &mut self,
        lit: &syn::Lit,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let (resolved_lit, resolved_type) = match lit {
            syn::Lit::Str(s) => (
                ResolvedLiteral::String(s.value()),
                ResolvedType::Primitive(PrimitiveType::String),
            ),
            syn::Lit::Int(i) => {
                let suffix = i.suffix();
                let ty = if suffix.contains("64") || suffix.contains("128") {
                    PrimitiveType::BigInt
                } else {
                    PrimitiveType::Number
                };
                (
                    ResolvedLiteral::Number(i.base10_digits().to_string()),
                    ResolvedType::Primitive(ty),
                )
            }
            syn::Lit::Float(f) => (
                ResolvedLiteral::Number(f.base10_digits().to_string()),
                ResolvedType::Primitive(PrimitiveType::Number),
            ),
            syn::Lit::Bool(b) => (
                ResolvedLiteral::Bool(b.value()),
                ResolvedType::Primitive(PrimitiveType::Bool),
            ),
            syn::Lit::Char(c) => (
                ResolvedLiteral::Char(c.value()),
                ResolvedType::Primitive(PrimitiveType::Char),
            ),
            _ => (ResolvedLiteral::Unit, ResolvedType::Unit),
        };
        (ResolvedExpressionKind::Literal(resolved_lit), resolved_type)
    }
}
