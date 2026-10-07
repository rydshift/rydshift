use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use crate::semantic::ResolvedItem;
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingIdentifier, BindingPattern, Declaration, FormalParameter, FormalParameterKind,
    FormalParameters, FunctionBody, FunctionType, Ident, Statement, TSNamespaceDeclarationBody,
    TSNamespaceDeclarationKind, TSTypeAnnotation,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_impl(
        &self,
        type_id: crate::registry::SymbolId,
        items: &[ResolvedItem],
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let type_name = match self.module.symbol_table.get(type_id)? {
            SymbolInfo::Struct { name, .. } | SymbolInfo::Enum { name, .. } => name,
            _ => return None,
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        let mut namespace_items = ArenaVec::new_in(self);
        for impl_item in items {
            if let ResolvedItem::Function { id, body } = impl_item
                && let Some(SymbolInfo::Function {
                    name, signature, ..
                }) = self.module.symbol_table.get(*id)
            {
                let function_name = self.escape_reserved_word(&name.to_case(Case::Camel));
                let parameters = ArenaVec::from_iter_in(
                    signature
                        .param_names
                        .iter()
                        .zip(signature.param_types.iter())
                        .map(|(param_name, param_type)| {
                            let ts_name = param_name.to_case(Case::Camel);
                            FormalParameter::new(
                                SPAN,
                                [],
                                BindingPattern::new_binding_identifier(
                                    SPAN,
                                    Ident::from_str_in(&ts_name, self),
                                    self,
                                ),
                                Some(TSTypeAnnotation::boxed(
                                    SPAN,
                                    type_compiler.compile(param_type),
                                    self,
                                )),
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
                let function = Declaration::new_function_declaration(
                    SPAN,
                    FunctionType::FunctionDeclaration,
                    Some(BindingIdentifier::new(
                        SPAN,
                        Ident::from_str_in(&function_name, self),
                        self,
                    )),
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
                    Some(TSTypeAnnotation::boxed(
                        SPAN,
                        type_compiler.compile(&signature.return_type),
                        self,
                    )),
                    Some(FunctionBody::boxed(
                        SPAN,
                        [],
                        self.compile_block(body),
                        self,
                    )),
                    self,
                );
                namespace_items.push(Statement::new_export_declaration(SPAN, function, self));
            }
        }

        if namespace_items.is_empty() {
            return None;
        }
        let declaration = Declaration::new_ts_namespace_declaration(
            SPAN,
            BindingIdentifier::new(SPAN, Ident::from_str_in(type_name, self), self),
            TSNamespaceDeclarationBody::new_ts_module_block(SPAN, [], namespace_items, self),
            TSNamespaceDeclarationKind::Namespace,
            false,
            self,
        );
        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        ))
    }
}
