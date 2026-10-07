use super::TsCodegen;
use crate::registry::{SymbolId, SymbolInfo};
use crate::semantic::ResolvedItem;
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    BindingIdentifier, Declaration, Ident, Statement, TSNamespaceDeclarationBody,
    TSNamespaceDeclarationKind,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_module(
        &self,
        id: SymbolId,
        items: &[ResolvedItem],
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Module { name, .. } = self.module.symbol_table.get(id)? else {
            return None;
        };

        let mut body_items = ArenaVec::new_in(self);
        for item in items {
            if let Some(generated) = self.generate_item(item) {
                body_items.extend(generated);
            }
        }
        let ts_name = name.to_case(Case::Camel);
        let declaration = Declaration::new_ts_namespace_declaration(
            SPAN,
            BindingIdentifier::new(SPAN, Ident::from_str_in(&ts_name, self), self),
            TSNamespaceDeclarationBody::new_ts_module_block(SPAN, [], body_items, self),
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
