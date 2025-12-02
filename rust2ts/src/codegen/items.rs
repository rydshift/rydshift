//! Item code generation - generates functions, structs, enums, etc.

use crate::codegen::types::TypeCompiler;
use crate::codegen::Codegen;
use crate::semantic::{EnumVariant, ResolvedItem, SymbolInfo};
use convert_case::{Case, Casing};
use swc_common::{SyntaxContext, DUMMY_SP};
use swc_ecma_ast::{
    Decl, ExportDecl, FnDecl, Function, Ident, ModuleDecl, ModuleItem, Param, Pat,
    TsInterfaceBody, TsInterfaceDecl, TsModuleBlock, TsModuleDecl, TsModuleName,
    TsNamespaceBody, TsPropertySignature, TsTypeAnn, TsTypeElement,
};

impl<'a, 'id> Codegen<'a, 'id> {
    pub(crate) fn generate_item(&self, item: &ResolvedItem<'id>) -> Option<Vec<ModuleItem>> {
        match item {
            ResolvedItem::Function { id, body } => self.generate_function(*id, body),
            ResolvedItem::Struct { id } => self.generate_struct(*id),
            ResolvedItem::Enum { id } => self.generate_enum(*id),
            ResolvedItem::Impl { type_id, items, .. } => self.generate_impl(*type_id, items),
            _ => None,
        }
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
                generics: _,
                owner_type: _,
            } => {
                let func_name = name.to_case(Case::Camel);
                let ident = Ident::new(func_name.into(), DUMMY_SP, SyntaxContext::empty());
                let type_compiler = TypeCompiler::new();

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

                // Generate function body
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

    fn generate_struct(&self, id: crate::semantic::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Struct {
                name,
                fields,
                generics: _,
                inherent_methods: _,
                implemented_traits: _,
            } => {
                let interface_name = name.clone();
                let ident = Ident::new(interface_name.into(), DUMMY_SP, SyntaxContext::empty());
                let type_compiler = TypeCompiler::new();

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
                    type_params: None,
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
                generics: _,
                inherent_methods: _,
                implemented_traits: _,
            } => {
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
                    // type EnumName = { tag: "Variant1", ... } | { tag: "Variant2", ... };
                    // This is complex, for now just generate a placeholder
                    let enum_name = name.clone();
                    let ident = Ident::new(enum_name.into(), DUMMY_SP, SyntaxContext::empty());

                    // For now, generate as any
                    let type_alias = swc_ecma_ast::TsTypeAliasDecl {
                        span: DUMMY_SP,
                        declare: false,
                        id: ident,
                        type_params: None,
                        type_ann: Box::new(swc_ecma_ast::TsType::TsKeywordType(
                            swc_ecma_ast::TsKeywordType {
                                span: DUMMY_SP,
                                kind: swc_ecma_ast::TsKeywordTypeKind::TsAnyKeyword,
                            },
                        )),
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
                        type_params: None,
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
