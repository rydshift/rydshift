use bon::Builder;
use convert_case::{Case::Camel, Casing};
use syn::ExprPath;

use crate::compilers::CompilerContext;

#[derive(Builder)]
pub struct ExprPathCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> ExprPathCompiler<'a> {
    pub fn compile(&self, expr_path: &ExprPath) -> String {
        let segments: Vec<String> = expr_path
            .path
            .segments
            .iter()
            .map(|seg| seg.ident.to_string().to_case(Camel))
            .collect();

        // Handle special cases
        match segments.join("::").as_str() {
            "Self" => {
                if let Some(type_ctx) = &self.context.current_type_context {
                    type_ctx.clone()
                } else {
                    "this".to_string()
                }
            }
            path_str => {
                // Convert :: to . for TypeScript
                path_str.replace("::", ".")
            }
        }
    }
}
