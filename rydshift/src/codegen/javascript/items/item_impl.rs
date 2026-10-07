use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use crate::semantic::ResolvedItem;
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::Ident;
use oxc_ast::ast::{
    BindingPattern, FormalParameter, FormalParameterKind, FormalParameters, Function, FunctionBody,
    FunctionType, Statement,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_impl(
        &self,
        type_id: crate::registry::SymbolId,
        items: &[ResolvedItem],
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let type_name = match self.module.symbol_table.get(type_id)? {
            SymbolInfo::Struct { name, .. } | SymbolInfo::Enum { name, .. } => name.clone(),
            _ => return None,
        };
        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let mut functions: Vec<(String, ArenaBox<'a, Function<'a>>)> = Vec::new();

        for implementation_item in items {
            if let ResolvedItem::Function { id, body } = implementation_item
                && let Some(SymbolInfo::Function {
                    name, signature, ..
                }) = self.module.symbol_table.get(*id)
            {
                let function_name = self.escape_reserved_word(&name.to_case(Case::Camel));
                let mut jsdoc_lines = Vec::new();
                let parameters = ArenaVec::from_iter_in(
                    signature
                        .param_names
                        .iter()
                        .zip(signature.param_types.iter())
                        .map(|(parameter_name, parameter_type)| {
                            let js_name = parameter_name.to_case(Case::Camel);
                            jsdoc_lines.push(format!(
                                "@param {{{}}} {}",
                                type_compiler.compile(parameter_type),
                                js_name
                            ));
                            FormalParameter::new(
                                SPAN,
                                [],
                                BindingPattern::new_binding_identifier(
                                    SPAN,
                                    Ident::from_str_in(&js_name, self),
                                    self,
                                ),
                                None,
                                None,
                                false,
                                None,
                                false,
                                false,
                                self,
                            )
                        }),
                    self,
                );
                jsdoc_lines.push(format!(
                    "@returns {{{}}}",
                    type_compiler.compile(&signature.return_type)
                ));
                let span = self.jsdoc(&jsdoc_lines);
                let function = Function::boxed(
                    span,
                    FunctionType::FunctionExpression,
                    None,
                    false,
                    false,
                    false,
                    None,
                    None,
                    FormalParameters::boxed(
                        SPAN,
                        FormalParameterKind::FormalParameter,
                        parameters,
                        None,
                        self,
                    ),
                    None,
                    Some(FunctionBody::boxed(
                        SPAN,
                        [],
                        self.compile_block(body),
                        self,
                    )),
                    self,
                );
                functions.push((function_name, function));
            }
        }
        if functions.is_empty() {
            None
        } else {
            Some(self.make_js_namespace(&type_name, functions, SPAN))
        }
    }
}
