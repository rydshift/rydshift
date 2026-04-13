use super::TsCodegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{ResolvedType, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    Decl, ExportDecl, FnDecl, Function, Ident, ModuleDecl, ModuleItem, Param, Pat, TsType,
    TsTypeAnn, TsTypeParam, TsTypeParamDecl, TsTypeParamInstantiation, TsTypeRef,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_function(
        &self,
        id: crate::registry::SymbolId,
        body: &crate::semantic::ResolvedBlock,
    ) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Function {
                name,
                signature,
                generics,
                owner_type: _,
                param_patterns,
                is_async,
            } => {
                let func_name = name.to_case(Case::Camel);
                let ident = Ident::new(func_name.into(), DUMMY_SP, SyntaxContext::empty());

                // Use type compiler that substitutes arithmetic generics with primitive union
                // and tracks shim type usage (Vec, Add, etc.)
                let type_compiler =
                    TypeCompiler::with_generics_and_shim_tracker(generics, self.shim_tracker());

                // Check which generics have Add bounds (these will use delegates instead of substitution)
                let has_add_bound = |bounds: &[ResolvedType]| -> bool {
                    bounds.iter().any(|b| match b {
                        ResolvedType::Named(n) => n.name == "Add",
                        ResolvedType::Generic(g) => g.base.name == "Add",
                        _ => false,
                    })
                };

                // Generate type parameters, filtering out those with arithmetic bounds
                // EXCEPT for Add-bounded generics which use runtime delegates
                let type_params = {
                    let params: Vec<TsTypeParam> = generics
                        .iter()
                        .filter(|g| {
                            // Keep if it has Add bound (delegate will be used)
                            // or if it doesn't have arithmetic bounds
                            has_add_bound(&g.bounds)
                                || !TypeCompiler::has_arithmetic_bounds(&g.bounds)
                        })
                        .map(|g| TsTypeParam {
                            span: DUMMY_SP,
                            name: Ident::new(
                                g.name.clone().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            is_in: false,
                            is_out: false,
                            is_const: false,
                            // Don't add arithmetic constraints for Add-bounded generics
                            constraint: if has_add_bound(&g.bounds) {
                                None
                            } else {
                                type_compiler.compile_trait_bounds(&g.bounds)
                            },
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
                            pat: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                                id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: Some(Box::new(TsTypeAnn {
                                    span: DUMMY_SP,
                                    type_ann: Box::new(type_compiler.compile(param_type)),
                                })),
                            }),
                        }
                    })
                    .collect();

                // Generate additional parameters for trait impl delegates (e.g., Add)
                let mut all_params = params;
                for generic in generics {
                    // Check if this generic has an Add bound
                    let has_add_bound = generic.bounds.iter().any(|b| match b {
                        ResolvedType::Named(n) => n.name == "Add",
                        ResolvedType::Generic(g) => g.base.name == "Add",
                        _ => false,
                    });

                    if has_add_bound {
                        // Mark Add as used in shim tracker
                        self.shim_tracker().mark_used(ShimType::Add);

                        // Create parameter: tImpl: Add<T>
                        let impl_param_name = format!("{}Impl", generic.name.to_case(Case::Camel));
                        let add_type = TsType::TsTypeRef(TsTypeRef {
                            span: DUMMY_SP,
                            type_name: swc_core::ecma::ast::TsEntityName::Ident(Ident::new(
                                "Add".into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            )),
                            type_params: Some(Box::new(TsTypeParamInstantiation {
                                span: DUMMY_SP,
                                params: vec![Box::new(TsType::TsTypeRef(TsTypeRef {
                                    span: DUMMY_SP,
                                    type_name: swc_core::ecma::ast::TsEntityName::Ident(
                                        Ident::new(
                                            generic.name.clone().into(),
                                            DUMMY_SP,
                                            SyntaxContext::empty(),
                                        ),
                                    ),
                                    type_params: None,
                                }))],
                            })),
                        });

                        all_params.push(Param {
                            span: DUMMY_SP,
                            decorators: Vec::new(),
                            pat: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                                id: Ident::new(
                                    impl_param_name.into(),
                                    DUMMY_SP,
                                    SyntaxContext::empty(),
                                ),
                                type_ann: Some(Box::new(TsTypeAnn {
                                    span: DUMMY_SP,
                                    type_ann: Box::new(add_type),
                                })),
                            }),
                        });
                    }
                }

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
                    params: all_params,
                    decorators: Vec::new(),
                    span: DUMMY_SP,
                    body: Some(body_block),
                    is_generator: false,
                    is_async: *is_async,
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
