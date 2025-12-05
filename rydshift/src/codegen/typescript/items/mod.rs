//! Item code generation - generates functions, structs, enums, etc.

mod item_const;
mod item_enum;
mod item_extern_crate;
mod item_foreign_mod;
mod item_function;
mod item_impl;
mod item_module;
mod item_static;
mod item_struct;
mod item_trait;
mod item_trait_alias;
mod item_type_alias;
mod item_union;
mod item_wasm_bindgen;

use super::TsCodegen;
use crate::semantic::{ResolvedItem, ResolvedPattern};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{Decl, Ident, ModuleItem, Stmt, VarDecl, VarDeclKind, VarDeclarator};

impl<'a, 'id> TsCodegen<'a, 'id> {
    pub(crate) fn generate_item(&self, item: &ResolvedItem<'id>) -> Option<Vec<ModuleItem>> {
        match item {
            ResolvedItem::Function { id, body } => self.generate_function(*id, body),
            ResolvedItem::Struct { id } => self.generate_struct(*id),
            ResolvedItem::Enum { id } => self.generate_enum(*id),
            ResolvedItem::Impl { type_id, items, .. } => self.generate_impl(*type_id, items),
            ResolvedItem::Const { name, value, .. } => self.generate_const(name, value),
            ResolvedItem::Module { id, items } => self.generate_module(*id, items),
            ResolvedItem::Static { id } => self.generate_static(*id),
            ResolvedItem::TypeAlias { id } => self.generate_type_alias(*id),
            ResolvedItem::Trait { id } => self.generate_trait(*id),
            ResolvedItem::ExternCrate { id } => self.generate_extern_crate(*id),
            ResolvedItem::TraitAlias { id } => self.generate_trait_alias(*id),
            ResolvedItem::Union { id } => self.generate_union(*id),
            ResolvedItem::ForeignModule { id } => self.generate_foreign_module(*id),
            ResolvedItem::WasmBindgenModule { id } => self.generate_wasm_bindgen_module(*id),
            // Items that don't generate code
            ResolvedItem::Use { .. } | ResolvedItem::Unknown { .. } => None
        }
    }

    /// Generates destructuring statements for function parameters with patterns
    pub(crate) fn generate_destructuring_statements(
        &self,
        param_names: &[String],
        param_patterns: &[Option<ResolvedPattern<'id>>],
    ) -> Vec<Stmt> {
        let mut stmts = Vec::new();

        for (i, pattern_opt) in param_patterns.iter().enumerate() {
            if let Some(pattern) = pattern_opt {
                let param_name = &param_names[i];
                let ts_param_name = if param_name.starts_with('_') {
                    param_name.clone()
                } else {
                    param_name.to_case(Case::Camel)
                };

                // Generate: const <pattern> = <param_name>;
                if let Some(destructuring_pat) = self.pattern_to_destructuring_pat(pattern) {
                    let var_decl = VarDecl {
                        span: DUMMY_SP,
                        kind: VarDeclKind::Const,
                        declare: false,
                        decls: vec![VarDeclarator {
                            span: DUMMY_SP,
                            name: destructuring_pat,
                            init: Some(Box::new(swc_core::ecma::ast::Expr::Ident(Ident::new(
                                ts_param_name.into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            )))),
                            definite: false,
                        }],
                        ctxt: SyntaxContext::empty(),
                    };

                    stmts.push(Stmt::Decl(Decl::Var(Box::new(var_decl))));
                }
            }
        }

        stmts
    }
}
