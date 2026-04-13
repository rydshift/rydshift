use super::JsCodegen;
use crate::codegen::javascript::shim_tracker::ShimType;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{ResolvedType, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, Span, SyntaxContext};
use swc_core::ecma::ast::{
    Decl, ExportDecl, FnDecl, Function, Ident, ModuleDecl, ModuleItem, Param, Pat,
};

impl<'a> JsCodegen<'a> {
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

                // Use type compiler for JSDoc generation
                let type_compiler =
                    TypeCompiler::with_generics_and_shim_tracker(generics, self.shim_tracker());

                // Check which generics have Add bounds (these will use delegates)
                let has_add_bound = |bounds: &[ResolvedType]| -> bool {
                    bounds.iter().any(|b| match b {
                        ResolvedType::Named(n) => n.name == "Add",
                        ResolvedType::Generic(g) => g.base.name == "Add",
                        _ => false,
                    })
                };

                // Build JSDoc lines
                let mut jsdoc_lines = Vec::new();

                // @template lines for generics
                for generic in generics {
                    // Keep if it has Add bound or doesn't have arithmetic bounds
                    if has_add_bound(&generic.bounds)
                        || !TypeCompiler::has_arithmetic_bounds(&generic.bounds)
                    {
                        if let Some(constraint) =
                            type_compiler.compile_trait_bounds(&generic.bounds)
                        {
                            jsdoc_lines
                                .push(format!("@template {{{}}} {}", constraint, generic.name));
                        } else {
                            jsdoc_lines.push(format!("@template {}", generic.name));
                        }
                    }
                }

                // @param lines for parameters
                for (param_name, param_type) in signature
                    .param_names
                    .iter()
                    .zip(signature.param_types.iter())
                {
                    let ts_name = if param_name.starts_with('_') {
                        param_name.clone()
                    } else {
                        param_name.to_case(Case::Camel)
                    };
                    let type_str = type_compiler.compile(param_type);
                    jsdoc_lines.push(format!("@param {{{}}} {}", type_str, ts_name));
                }

                // Add @param for implicit Add impl parameters
                for generic in generics {
                    if has_add_bound(&generic.bounds) {
                        self.shim_tracker().mark_used(ShimType::Add);
                        let impl_param_name = format!("{}Impl", generic.name.to_case(Case::Camel));
                        jsdoc_lines.push(format!(
                            "@param {{Add<{}>}} {}",
                            generic.name, impl_param_name
                        ));
                    }
                }

                // @returns line
                let return_type_str = type_compiler.compile(&signature.return_type);
                jsdoc_lines.push(format!("@returns {{{}}}", return_type_str));

                // Generate parameters without type annotations
                let params: Vec<Param> = signature
                    .param_names
                    .iter()
                    .map(|param_name| {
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
                                type_ann: None,
                            }),
                        }
                    })
                    .collect();

                // Add implicit Add impl parameters (without type annotations)
                let mut all_params = params;
                for generic in generics {
                    if has_add_bound(&generic.bounds) {
                        let impl_param_name = format!("{}Impl", generic.name.to_case(Case::Camel));
                        all_params.push(Param {
                            span: DUMMY_SP,
                            decorators: Vec::new(),
                            pat: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                                id: Ident::new(
                                    impl_param_name.into(),
                                    DUMMY_SP,
                                    SyntaxContext::empty(),
                                ),
                                type_ann: None,
                            }),
                        });
                    }
                }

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

                // Get a unique position for this function and attach JSDoc
                let comment_pos = self.next_comment_pos();
                self.attach_jsdoc(comment_pos, jsdoc_lines);

                let function = Function {
                    params: all_params,
                    decorators: Vec::new(),
                    span: Span::new(comment_pos, comment_pos),
                    body: Some(body_block),
                    is_generator: false,
                    is_async: *is_async,
                    type_params: None,
                    return_type: None,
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
