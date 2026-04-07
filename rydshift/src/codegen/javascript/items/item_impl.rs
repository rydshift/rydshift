use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use crate::semantic::ResolvedItem;
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, Span, SyntaxContext};
use swc_core::ecma::ast::{Function, Ident, ModuleItem, Param, Pat};

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_impl(
        &self,
        type_id: crate::registry::SymbolId,
        items: &[ResolvedItem],
    ) -> Option<Vec<ModuleItem>> {
        // Generate a namespace with the type name containing all impl methods
        let type_name = if let Some(info) = self.module.symbol_table.get(type_id) {
            match info {
                SymbolInfo::Struct { name, .. } => name.clone(),
                SymbolInfo::Enum { name, .. } => name.clone(),
                _ => return None,
            }
        } else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let mut functions: Vec<(String, Function)> = Vec::new();

        for impl_item in items {
            if let ResolvedItem::Function { id, body } = impl_item
                && let Some(SymbolInfo::Function {
                    name, signature, ..
                }) = self.module.symbol_table.get(*id)
            {
                // Convert to camelCase and escape reserved words
                let func_name = self.escape_reserved_word(&name.to_case(Case::Camel));

                // Build JSDoc lines
                let mut jsdoc_lines = Vec::new();
                for (param_name, param_type) in signature
                    .param_names
                    .iter()
                    .zip(signature.param_types.iter())
                {
                    let ts_name = param_name.to_case(Case::Camel);
                    let type_str = type_compiler.compile(param_type);
                    jsdoc_lines.push(format!("@param {{{}}} {}", type_str, ts_name));
                }
                let return_type_str = type_compiler.compile(&signature.return_type);
                jsdoc_lines.push(format!("@returns {{{}}}", return_type_str));

                // Generate parameters without type annotations
                let params: Vec<Param> = signature
                    .param_names
                    .iter()
                    .map(|param_name| {
                        let ts_name = param_name.to_case(Case::Camel);
                        Param {
                            span: DUMMY_SP,
                            decorators: Vec::new(),
                            pat: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                                id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: None,
                            }),
                        }
                    })
                    .collect();

                let body_block = Some(self.compile_block(body));

                // Attach JSDoc comment to the function
                let comment_pos = self.next_comment_pos();
                self.attach_jsdoc(comment_pos, jsdoc_lines);

                let function = Function {
                    params,
                    decorators: Vec::new(),
                    span: Span::new(comment_pos, comment_pos),
                    body: body_block,
                    is_generator: false,
                    is_async: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                };

                functions.push((func_name, function));
            }
        }

        if functions.is_empty() {
            return None;
        }

        // Use the JavaScript-compatible namespace helper
        Some(self.make_js_namespace(&type_name, functions, None))
    }
}
