use crate::codegen::types::TypeCompiler;
use crate::codegen::Codegen;
use crate::semantic::SymbolInfo;
use convert_case::{Case, Casing};
use swc_common::{SyntaxContext, DUMMY_SP};
use swc_ecma_ast::{
    Decl, ExportDecl, FnDecl, Function, Ident, ModuleDecl, ModuleItem, Param, Pat, TsTypeAnn,
    TsTypeParam, TsTypeParamDecl,
};

impl<'a, 'id> Codegen<'a, 'id> {
    pub(crate) fn generate_function(
        &self,
        id: crate::semantic::SymbolId,
        body: &crate::semantic::ResolvedBlock<'id>,
    ) -> Option<Vec<ModuleItem>> {
    let info = self.module.symbol_table.get(id)?;
    match info {
        SymbolInfo::Function {
            name,
            signature,
            generics,
            owner_type: _,
            param_patterns,
        } => {
            let func_name = name.to_case(Case::Camel);
            let ident = Ident::new(func_name.into(), DUMMY_SP, SyntaxContext::empty());

            // Use type compiler that substitutes arithmetic generics with primitive union
            let type_compiler = TypeCompiler::with_generics(generics);

            // Generate type parameters, filtering out those with arithmetic bounds
            // (they get substituted with number | bigint | string instead)
            let type_params = {
                let params: Vec<TsTypeParam> = generics
                    .iter()
                    .filter(|g| !TypeCompiler::has_arithmetic_bounds(&g.bounds))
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
                if params.is_empty() {
                    None
                } else {
                    Some(Box::new(TsTypeParamDecl {
                        span: DUMMY_SP,
                        params,
                    }))
                }
            };

            // Generate parameters from signature
            let params: Vec<Param> = signature
                .param_names
                .iter()
                .zip(signature.param_types.iter())
                .map(|(param_name, param_type)| {
                    let ts_name = if param_name.starts_with('_') {
                        param_name.clone()
                    } else {
                        param_name.to_case(Case::Camel)
                    };
                    Param {
                        span: DUMMY_SP,
                        decorators: Vec::new(),
                        pat: Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: Some(Box::new(TsTypeAnn {
                                span: DUMMY_SP,
                                type_ann: Box::new(type_compiler.compile(param_type)),
                            })),
                        }),
                    }
                })
                .collect();

            let return_type = Some(Box::new(TsTypeAnn {
                span: DUMMY_SP,
                type_ann: Box::new(type_compiler.compile(&signature.return_type)),
            }));

            // Generate function body with destructuring statements prepended
            let mut body_block = self.compile_block(body);

            // Generate destructuring statements for parameters with patterns
            let destructuring_stmts =
                self.generate_destructuring_statements(&signature.param_names, param_patterns);

            // Prepend destructuring statements to the function body
            if !destructuring_stmts.is_empty() {
                let mut new_stmts = destructuring_stmts;
                new_stmts.extend(body_block.stmts);
                body_block.stmts = new_stmts;
            }

            let function = Function {
                params,
                decorators: Vec::new(),
                span: DUMMY_SP,
                body: Some(body_block),
                is_generator: false,
                is_async: false,
                type_params,
                return_type,
                ctxt: SyntaxContext::empty(),
            };

            let decl = Decl::Fn(FnDecl {
                ident,
                declare: false,
                function: Box::new(function),
            });

            Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                ExportDecl {
                    span: DUMMY_SP,
                    decl,
                },
            ))])
        }
        _ => None,
        }
    }
}
