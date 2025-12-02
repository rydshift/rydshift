//! Item code generation - generates functions, structs, enums, etc.

use crate::codegen::types::TypeCompiler;
use crate::codegen::Codegen;
use crate::semantic::{EnumVariant, ResolvedItem, ResolvedPattern, SymbolInfo};
use convert_case::{Case, Casing};
use swc_common::{SyntaxContext, DUMMY_SP};
use swc_ecma_ast::{
    BlockStmt, Decl, ExportDecl, FnDecl, Function, Ident, ModuleDecl, ModuleItem, Param, Pat,
    Stmt, TsInterfaceBody, TsInterfaceDecl, TsModuleBlock, TsModuleDecl, TsModuleName,
    TsNamespaceBody, TsPropertySignature, TsTypeAnn, TsTypeElement, TsTypeParam,
    TsTypeParamDecl, VarDecl, VarDeclKind, VarDeclarator,
};

impl<'a, 'id> Codegen<'a, 'id> {
    pub(crate) fn generate_item(&self, item: &ResolvedItem<'id>) -> Option<Vec<ModuleItem>> {
        match item {
            ResolvedItem::Function { id, body } => self.generate_function(*id, body),
            ResolvedItem::Struct { id } => self.generate_struct(*id),
            ResolvedItem::Enum { id } => self.generate_enum(*id),
            ResolvedItem::Impl { type_id, items, .. } => self.generate_impl(*type_id, items),
            ResolvedItem::Const { name, value, .. } => self.generate_const(name, value),
            _ => None,
        }
    }

    fn generate_const(
        &self,
        name: &str,
        value: &crate::semantic::ResolvedExpression<'id>,
    ) -> Option<Vec<ModuleItem>> {
        use convert_case::{Case, Casing};

        // Generate the value expression
        let value_expr = self.compile_expr(value);

        // Convert name to UPPER_SNAKE_CASE for TypeScript constants
        let const_name = name.to_case(Case::UpperSnake);

        // Create const declaration: export const CONST_NAME = value;
        let var_decl = swc_ecma_ast::VarDecl {
            span: DUMMY_SP,
            kind: swc_ecma_ast::VarDeclKind::Const,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(const_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                }),
                init: Some(Box::new(value_expr)),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        };

        Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
            ExportDecl {
                span: DUMMY_SP,
                decl: Decl::Var(Box::new(var_decl)),
            },
        ))])
    }

    fn generate_function(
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
                let type_compiler = TypeCompiler::new();

                // Generate type parameters from generics
                let type_params = if generics.is_empty() {
                    None
                } else {
                    let params: Vec<TsTypeParam> = generics
                        .iter()
                        .map(|g| TsTypeParam {
                            span: DUMMY_SP,
                            name: Ident::new(g.clone().into(), DUMMY_SP, SyntaxContext::empty()),
                            is_in: false,
                            is_out: false,
                            is_const: false,
                            constraint: None,
                            default: None,
                        })
                        .collect();
                    Some(Box::new(TsTypeParamDecl {
                        span: DUMMY_SP,
                        params,
                    }))
                };

                // Generate parameters from signature
                let params: Vec<Param> = signature
                    .param_names
                    .iter()
                    .zip(signature.param_types.iter())
                    .map(|(param_name, param_type)| {
                        let ts_name = param_name.to_case(Case::Camel);
                        Param {
                            span: DUMMY_SP,
                            decorators: Vec::new(),
                            pat: Pat::Ident(swc_ecma_ast::BindingIdent {
                                id: Ident::new(
                                    ts_name.into(),
                                    DUMMY_SP,
                                    SyntaxContext::empty(),
                                ),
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
                let destructuring_stmts = self.generate_destructuring_statements(
                    &signature.param_names,
                    param_patterns,
                );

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

    /// Generates destructuring statements for function parameters with patterns
    fn generate_destructuring_statements(
        &self,
        param_names: &[String],
        param_patterns: &[Option<ResolvedPattern<'id>>],
    ) -> Vec<Stmt> {
        let mut stmts = Vec::new();

        for (i, pattern_opt) in param_patterns.iter().enumerate() {
            if let Some(pattern) = pattern_opt {
                let param_name = &param_names[i];
                let ts_param_name = param_name.to_case(Case::Camel);

                // Generate: const <pattern> = <param_name>;
                if let Some(destructuring_pat) = self.pattern_to_destructuring_pat(pattern) {
                    let var_decl = VarDecl {
                        span: DUMMY_SP,
                        kind: VarDeclKind::Const,
                        declare: false,
                        decls: vec![VarDeclarator {
                            span: DUMMY_SP,
                            name: destructuring_pat,
                            init: Some(Box::new(swc_ecma_ast::Expr::Ident(Ident::new(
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

    /// Converts a ResolvedPattern to a TypeScript destructuring pattern (Pat)
    fn pattern_to_destructuring_pat(&self, pattern: &ResolvedPattern<'id>) -> Option<Pat> {
        match pattern {
            ResolvedPattern::Identifier { name, .. } => {
                let ts_name = name.to_case(Case::Camel);
                Some(Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                }))
            }
            ResolvedPattern::Tuple(elements) => {
                let elem_pats: Vec<Option<Pat>> = elements
                    .iter()
                    .map(|p| self.pattern_to_destructuring_pat(p))
                    .collect();
                Some(Pat::Array(swc_ecma_ast::ArrayPat {
                    span: DUMMY_SP,
                    elems: elem_pats,
                    optional: false,
                    type_ann: None,
                }))
            }
            ResolvedPattern::Struct { fields, .. } => {
                let props: Vec<swc_ecma_ast::ObjectPatProp> = fields
                    .iter()
                    .filter_map(|(field_name, subpattern)| {
                        let ts_field_name = field_name.to_case(Case::Camel);

                        // Check if we can use shorthand syntax { x } instead of { x: x }
                        if let ResolvedPattern::Identifier { name: binding_name, .. } = subpattern {
                            let binding_ts_name = binding_name.to_case(Case::Camel);
                            if ts_field_name == binding_ts_name {
                                // Use shorthand: { x } instead of { x: x }
                                return Some(swc_ecma_ast::ObjectPatProp::Assign(
                                    swc_ecma_ast::AssignPatProp {
                                        span: DUMMY_SP,
                                        key: Ident::new(ts_field_name.into(), DUMMY_SP, SyntaxContext::empty()).into(),
                                        value: None,
                                    },
                                ));
                            }
                        }

                        let value_pat = self.pattern_to_destructuring_pat(subpattern)?;
                        Some(swc_ecma_ast::ObjectPatProp::KeyValue(
                            swc_ecma_ast::KeyValuePatProp {
                                key: swc_ecma_ast::PropName::Ident(
                                    swc_ecma_ast::IdentName::new(ts_field_name.into(), DUMMY_SP)
                                ),
                                value: Box::new(value_pat),
                            },
                        ))
                    })
                    .collect();
                Some(Pat::Object(swc_ecma_ast::ObjectPat {
                    span: DUMMY_SP,
                    props,
                    optional: false,
                    type_ann: None,
                }))
            }
            ResolvedPattern::Wildcard => {
                // Use underscore for wildcard
                Some(Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new("_".into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                }))
            }
            ResolvedPattern::At { name, .. } => {
                // For @ patterns, just use the name
                let ts_name = name.to_case(Case::Camel);
                Some(Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                }))
            }
            ResolvedPattern::Slice { front, middle, .. } => {
                let mut elem_pats: Vec<Option<Pat>> = front
                    .iter()
                    .map(|p| self.pattern_to_destructuring_pat(p))
                    .collect();

                // Add rest element if there's a middle binding
                if let Some(rest_id) = middle {
                    if let Some(crate::semantic::SymbolInfo::Variable { name, .. }) =
                        self.module.symbol_table.get(*rest_id)
                    {
                        let ts_name = name.to_case(Case::Camel);
                        elem_pats.push(Some(Pat::Rest(swc_ecma_ast::RestPat {
                            span: DUMMY_SP,
                            dot3_token: DUMMY_SP,
                            arg: Box::new(Pat::Ident(swc_ecma_ast::BindingIdent {
                                id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: None,
                            })),
                            type_ann: None,
                        })));
                    }
                }

                Some(Pat::Array(swc_ecma_ast::ArrayPat {
                    span: DUMMY_SP,
                    elems: elem_pats,
                    optional: false,
                    type_ann: None,
                }))
            }
            _ => None, // Other patterns not yet supported
        }
    }

    fn generate_struct(&self, id: crate::semantic::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Struct {
                name,
                fields,
                generics,
                inherent_methods: _,
                implemented_traits: _,
            } => {
                // Unit structs (no fields) become empty namespaces
                // This allows them to have static methods via impl blocks
                if fields.is_empty() {
                    let namespace_decl = TsModuleDecl {
                        span: DUMMY_SP,
                        declare: false,
                        global: false,
                        namespace: true,
                        id: TsModuleName::Ident(Ident::new(
                            name.clone().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )),
                        body: Some(TsNamespaceBody::TsModuleBlock(TsModuleBlock {
                            span: DUMMY_SP,
                            body: vec![],
                        })),
                    };

                    return Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                        ExportDecl {
                            span: DUMMY_SP,
                            decl: Decl::TsModule(Box::new(namespace_decl)),
                        },
                    ))]);
                }

                // Regular structs with fields become interfaces
                let interface_name = name.clone();
                let ident = Ident::new(interface_name.into(), DUMMY_SP, SyntaxContext::empty());
                let type_compiler = TypeCompiler::new();

                // Generate type parameters from generics
                let type_params = if generics.is_empty() {
                    None
                } else {
                    let params: Vec<TsTypeParam> = generics
                        .iter()
                        .map(|g| TsTypeParam {
                            span: DUMMY_SP,
                            name: Ident::new(g.clone().into(), DUMMY_SP, SyntaxContext::empty()),
                            is_in: false,
                            is_out: false,
                            is_const: false,
                            constraint: None,
                            default: None,
                        })
                        .collect();
                    Some(Box::new(TsTypeParamDecl {
                        span: DUMMY_SP,
                        params,
                    }))
                };

                // Generate interface properties for fields
                let body: Vec<TsTypeElement> = fields
                    .iter()
                    .map(|(field_name, field_type)| {
                        let ts_name = field_name.to_case(Case::Camel);
                        TsTypeElement::TsPropertySignature(TsPropertySignature {
                            span: DUMMY_SP,
                            readonly: false,
                            key: Box::new(swc_ecma_ast::Expr::Ident(Ident::new(
                                ts_name.into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))),
                            computed: false,
                            optional: false,
                            type_ann: Some(Box::new(TsTypeAnn {
                                span: DUMMY_SP,
                                type_ann: Box::new(type_compiler.compile(field_type)),
                            })),
                        })
                    })
                    .collect();

                let interface_decl = TsInterfaceDecl {
                    span: DUMMY_SP,
                    id: ident,
                    declare: false,
                    type_params,
                    extends: Vec::new(),
                    body: TsInterfaceBody {
                        span: DUMMY_SP,
                        body,
                    },
                };

                Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                    ExportDecl {
                        span: DUMMY_SP,
                        decl: Decl::TsInterface(Box::new(interface_decl)),
                    },
                ))])
            }
            _ => None,
        }
    }

    fn generate_enum(&self, id: crate::semantic::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Enum {
                name,
                variants,
                generics,
                inherent_methods: _,
                implemented_traits: _,
            } => {
                // Generate type parameters from generics
                let type_params = if generics.is_empty() {
                    None
                } else {
                    let params: Vec<TsTypeParam> = generics
                        .iter()
                        .map(|g| TsTypeParam {
                            span: DUMMY_SP,
                            name: Ident::new(g.clone().into(), DUMMY_SP, SyntaxContext::empty()),
                            is_in: false,
                            is_out: false,
                            is_const: false,
                            constraint: None,
                            default: None,
                        })
                        .collect();
                    Some(Box::new(TsTypeParamDecl {
                        span: DUMMY_SP,
                        params,
                    }))
                };
                // For Rust enums, generate TypeScript type alias with union
                // For simple enums (unit variants), use string literal union
                // For complex enums, use discriminated union

                let has_data = variants.iter().any(|(_, variant)| {
                    match variant {
                        EnumVariant::Unit => false,
                        EnumVariant::Tuple(fields) => !fields.is_empty(),
                        EnumVariant::Struct(fields) => !fields.is_empty(),
                    }
                });

                if has_data {
                    // Generate discriminated union type
                    // type EnumName = { tag: "Variant1" } | { tag: "Variant2", 0: number } | ...
                    let type_compiler = TypeCompiler::new();
                    let variant_types: Vec<swc_ecma_ast::TsType> = variants
                        .iter()
                        .map(|(variant_name, variant)| {
                            // Create object type with tag and fields
                            let mut members: Vec<swc_ecma_ast::TsTypeElement> = vec![
                                // tag: "VariantName"
                                swc_ecma_ast::TsTypeElement::TsPropertySignature(
                                    TsPropertySignature {
                                        span: DUMMY_SP,
                                        readonly: true,
                                        key: Box::new(swc_ecma_ast::Expr::Ident(Ident::new(
                                            "tag".into(),
                                            DUMMY_SP,
                                            SyntaxContext::empty(),
                                        ))),
                                        computed: false,
                                        optional: false,
                                        type_ann: Some(Box::new(TsTypeAnn {
                                            span: DUMMY_SP,
                                            type_ann: Box::new(swc_ecma_ast::TsType::TsLitType(
                                                swc_ecma_ast::TsLitType {
                                                    span: DUMMY_SP,
                                                    lit: swc_ecma_ast::TsLit::Str(
                                                        swc_ecma_ast::Str {
                                                            span: DUMMY_SP,
                                                            value: variant_name.clone().into(),
                                                            raw: None,
                                                        },
                                                    ),
                                                },
                                            )),
                                        })),
                                    },
                                ),
                            ];

                            // Add variant data fields
                            match variant {
                                EnumVariant::Unit => {}
                                EnumVariant::Tuple(fields) => {
                                    for (idx, field_type) in fields.iter().enumerate() {
                                        members.push(swc_ecma_ast::TsTypeElement::TsPropertySignature(
                                            TsPropertySignature {
                                                span: DUMMY_SP,
                                                readonly: false,
                                                key: Box::new(swc_ecma_ast::Expr::Lit(
                                                    swc_ecma_ast::Lit::Num(swc_ecma_ast::Number {
                                                        span: DUMMY_SP,
                                                        value: idx as f64,
                                                        raw: None,
                                                    }),
                                                )),
                                                computed: false,
                                                optional: false,
                                                type_ann: Some(Box::new(TsTypeAnn {
                                                    span: DUMMY_SP,
                                                    type_ann: Box::new(
                                                        type_compiler.compile(field_type),
                                                    ),
                                                })),
                                            },
                                        ));
                                    }
                                }
                                EnumVariant::Struct(fields) => {
                                    for (field_name, field_type) in fields {
                                        members.push(swc_ecma_ast::TsTypeElement::TsPropertySignature(
                                            TsPropertySignature {
                                                span: DUMMY_SP,
                                                readonly: false,
                                                key: Box::new(swc_ecma_ast::Expr::Ident(Ident::new(
                                                    field_name.clone().into(),
                                                    DUMMY_SP,
                                                    SyntaxContext::empty(),
                                                ))),
                                                computed: false,
                                                optional: false,
                                                type_ann: Some(Box::new(TsTypeAnn {
                                                    span: DUMMY_SP,
                                                    type_ann: Box::new(
                                                        type_compiler.compile(field_type),
                                                    ),
                                                })),
                                            },
                                        ));
                                    }
                                }
                            }

                            swc_ecma_ast::TsType::TsTypeLit(swc_ecma_ast::TsTypeLit {
                                span: DUMMY_SP,
                                members,
                            })
                        })
                        .collect();

                    let union_type = if variant_types.len() == 1 {
                        variant_types.into_iter().next().unwrap()
                    } else {
                        swc_ecma_ast::TsType::TsUnionOrIntersectionType(
                            swc_ecma_ast::TsUnionOrIntersectionType::TsUnionType(
                                swc_ecma_ast::TsUnionType {
                                    span: DUMMY_SP,
                                    types: variant_types.into_iter().map(Box::new).collect(),
                                },
                            ),
                        )
                    };

                    let enum_name = name.clone();
                    let ident = Ident::new(enum_name.into(), DUMMY_SP, SyntaxContext::empty());

                    let type_alias = swc_ecma_ast::TsTypeAliasDecl {
                        span: DUMMY_SP,
                        declare: false,
                        id: ident,
                        type_params: type_params.clone(),
                        type_ann: Box::new(union_type),
                    };

                    Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                        ExportDecl {
                            span: DUMMY_SP,
                            decl: Decl::TsTypeAlias(Box::new(type_alias)),
                        },
                    ))])
                } else {
                    // Simple enum - generate string literal union
                    let variant_types: Vec<swc_ecma_ast::TsType> = variants.keys().map(|variant_name| {
                            swc_ecma_ast::TsType::TsLitType(swc_ecma_ast::TsLitType {
                                span: DUMMY_SP,
                                lit: swc_ecma_ast::TsLit::Str(swc_ecma_ast::Str {
                                    span: DUMMY_SP,
                                    value: variant_name.clone().into(),
                                    raw: None,
                                }),
                            })
                        })
                        .collect();

                    let union_type = if variant_types.len() == 1 {
                        variant_types.into_iter().next().unwrap()
                    } else {
                        swc_ecma_ast::TsType::TsUnionOrIntersectionType(
                            swc_ecma_ast::TsUnionOrIntersectionType::TsUnionType(
                                swc_ecma_ast::TsUnionType {
                                    span: DUMMY_SP,
                                    types: variant_types.into_iter().map(Box::new).collect(),
                                },
                            ),
                        )
                    };

                    let enum_name = name.clone();
                    let ident = Ident::new(enum_name.into(), DUMMY_SP, SyntaxContext::empty());

                    let type_alias = swc_ecma_ast::TsTypeAliasDecl {
                        span: DUMMY_SP,
                        declare: false,
                        id: ident,
                        type_params,
                        type_ann: Box::new(union_type),
                    };

                    Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                        ExportDecl {
                            span: DUMMY_SP,
                            decl: Decl::TsTypeAlias(Box::new(type_alias)),
                        },
                    ))])
                }
            }
            _ => None,
        }
    }

    fn generate_impl(
        &self,
        type_id: crate::semantic::SymbolId,
        items: &[ResolvedItem<'id>],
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

        let type_compiler = TypeCompiler::new();
        let mut namespace_items = Vec::new();

        for impl_item in items {
            if let ResolvedItem::Function { id, body } = impl_item
                && let Some(SymbolInfo::Function { name, signature, .. }) =
                    self.module.symbol_table.get(*id)
                {
                    // Escape reserved words
                    let func_name = escape_reserved_word(name);

                    let ident = Ident::new(func_name.into(), DUMMY_SP, SyntaxContext::empty());

                    let params: Vec<Param> = signature
                        .param_names
                        .iter()
                        .zip(signature.param_types.iter())
                        .map(|(param_name, param_type)| {
                            let ts_name = param_name.to_case(Case::Camel);
                            Param {
                                span: DUMMY_SP,
                                decorators: Vec::new(),
                                pat: Pat::Ident(swc_ecma_ast::BindingIdent {
                                    id: Ident::new(
                                        ts_name.into(),
                                        DUMMY_SP,
                                        SyntaxContext::empty(),
                                    ),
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

                    let body_block = Some(self.compile_block(body));

                    let function = Function {
                        params,
                        decorators: Vec::new(),
                        span: DUMMY_SP,
                        body: body_block,
                        is_generator: false,
                        is_async: false,
                        type_params: None,
                        return_type,
                        ctxt: SyntaxContext::empty(),
                    };

                    let fn_decl = Decl::Fn(FnDecl {
                        ident,
                        declare: false,
                        function: Box::new(function),
                    });

                    // Each function in the namespace needs to be exported
                    namespace_items.push(ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                        ExportDecl {
                            span: DUMMY_SP,
                            decl: fn_decl,
                        },
                    )));
                }
        }

        if namespace_items.is_empty() {
            return None;
        }

        // Create the namespace declaration
        let namespace_decl = TsModuleDecl {
            span: DUMMY_SP,
            declare: false,
            global: false,
            namespace: true, // This makes it a namespace (not a module)
            id: TsModuleName::Ident(Ident::new(
                type_name.into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            )),
            body: Some(TsNamespaceBody::TsModuleBlock(TsModuleBlock {
                span: DUMMY_SP,
                body: namespace_items,
            })),
        };

        Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
            ExportDecl {
                span: DUMMY_SP,
                decl: Decl::TsModule(Box::new(namespace_decl)),
            },
        ))])
    }
}

/// Escapes TypeScript/JavaScript reserved words
fn escape_reserved_word(name: &str) -> String {
    match name {
        // Special case: "new" becomes "make" (more idiomatic)
        "new" => "make".to_string(),
        // Other keywords get underscore suffix
        "delete" | "typeof" | "void" | "in" | "instanceof" | "this" | "super"
        | "class" | "extends" | "const" | "let" | "var" | "function" | "return" | "if"
        | "else" | "for" | "while" | "do" | "switch" | "case" | "break" | "continue"
        | "default" | "throw" | "try" | "catch" | "finally" | "with" | "yield" | "async"
        | "await" | "import" | "export" | "static" | "public" | "private" | "protected"
        | "implements" | "interface" | "package" | "enum" | "null" | "true" | "false"
        | "undefined" | "debugger" => format!("{}_", name),
        _ => name.to_string(),
    }
}
