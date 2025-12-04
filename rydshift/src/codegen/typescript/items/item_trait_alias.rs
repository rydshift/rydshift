//! Trait alias code generation - generates TypeScript intersection types from Rust trait aliases
//!
//! Rust: `trait Foo = Bar + Baz;`
//! TypeScript: `export type Foo = Bar & Baz;`

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::semantic::{SymbolId, SymbolInfo};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{
    Decl, ExportDecl, Ident, ModuleDecl, ModuleItem, TsTypeAliasDecl, TsTypeParam,
    TsTypeParamDecl,
};

impl<'a, 'id> TsCodegen<'a, 'id> {
    /// Generate TypeScript for trait alias.
    ///
    /// Converts Rust trait alias `trait Foo = Bar + Baz;` to TypeScript
    /// intersection type `export type Foo = Bar & Baz;`.
    pub(crate) fn generate_trait_alias(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        let SymbolInfo::TraitAlias {
            name,
            bounds,
            generics,
        } = symbol
        else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());

        // Generate type parameters from generics with constraints from bounds
        let type_params = if generics.is_empty() {
            None
        } else {
            let params: Vec<TsTypeParam> = generics
                .iter()
                .map(|g| TsTypeParam {
                    span: DUMMY_SP,
                    name: Ident::new(g.name.clone().into(), DUMMY_SP, SyntaxContext::empty()),
                    is_in: false,
                    is_out: false,
                    is_const: false,
                    constraint: type_compiler.compile_trait_bounds(&g.bounds),
                    default: None,
                })
                .collect();
            Some(Box::new(TsTypeParamDecl {
                span: DUMMY_SP,
                params,
            }))
        };

        // Compile bounds to TypeScript types
        let compiled_bounds: Vec<swc_ecma_ast::TsType> =
            bounds.iter().map(|b| type_compiler.compile(b)).collect();

        // Create intersection type: Bar & Baz
        let type_ann = if compiled_bounds.is_empty() {
            // Empty trait alias -> unknown
            swc_ecma_ast::TsType::TsKeywordType(swc_ecma_ast::TsKeywordType {
                span: DUMMY_SP,
                kind: swc_ecma_ast::TsKeywordTypeKind::TsUnknownKeyword,
            })
        } else if compiled_bounds.len() == 1 {
            compiled_bounds.into_iter().next().unwrap()
        } else {
            swc_ecma_ast::TsType::TsUnionOrIntersectionType(
                swc_ecma_ast::TsUnionOrIntersectionType::TsIntersectionType(
                    swc_ecma_ast::TsIntersectionType {
                        span: DUMMY_SP,
                        types: compiled_bounds.into_iter().map(Box::new).collect(),
                    },
                ),
            )
        };

        let type_alias = TsTypeAliasDecl {
            span: DUMMY_SP,
            declare: false,
            id: Ident::new(name.clone().into(), DUMMY_SP, SyntaxContext::empty()),
            type_params,
            type_ann: Box::new(type_ann),
        };

        Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
            ExportDecl {
                span: DUMMY_SP,
                decl: Decl::TsTypeAlias(Box::new(type_alias)),
            },
        ))])
    }
}
