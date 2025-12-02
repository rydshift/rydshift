//! Statement code generation - translates ResolvedStatement to SWC Stmt

use crate::semantic::{ResolvedBlock, ResolvedStatement};
use convert_case::{Case, Casing};
use swc_common::{SyntaxContext, DUMMY_SP};
use swc_ecma_ast::{BlockStmt, Decl, ExprStmt, Ident, IdentName, Pat, ReturnStmt, Stmt, VarDecl, VarDeclKind, VarDeclarator};

use super::Codegen;

impl<'a, 'id> Codegen<'a, 'id> {
    /// Compile a resolved statement into an SWC statement
    pub(crate) fn compile_stmt(&self, stmt: &ResolvedStatement<'id>) -> Vec<Stmt> {
        match stmt {
            ResolvedStatement::Let { pattern, initializer, .. } => {
                self.compile_let_stmt(pattern, initializer.as_deref())
            }
            ResolvedStatement::Expression(expr) => {
                vec![Stmt::Expr(ExprStmt {
                    span: DUMMY_SP,
                    expr: Box::new(self.compile_expr(expr)),
                })]
            }
            ResolvedStatement::Item(_) => {
                // Items are handled separately at the module level
                vec![]
            }
        }
    }

    fn compile_let_stmt(
        &self,
        pattern: &crate::semantic::ResolvedPattern<'id>,
        initializer: Option<&crate::semantic::ResolvedExpression<'id>>,
    ) -> Vec<Stmt> {
        let pat = self.compile_pattern(pattern);
        let init = initializer.map(|e| Box::new(self.compile_expr(e)));

        // Use `const` for immutable bindings, `let` for mutable
        // Rust: `let x` -> TS: `const x`
        // Rust: `let mut x` -> TS: `let x`
        let kind = if self.is_pattern_mutable(pattern) {
            VarDeclKind::Let
        } else {
            VarDeclKind::Const
        };

        vec![Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: pat,
                init,
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })))]
    }

    /// Check if a pattern contains any mutable bindings
    fn is_pattern_mutable(&self, pattern: &crate::semantic::ResolvedPattern<'id>) -> bool {
        match pattern {
            crate::semantic::ResolvedPattern::Identifier { is_mut, .. } => *is_mut,
            crate::semantic::ResolvedPattern::Tuple(patterns) => {
                patterns.iter().any(|p| self.is_pattern_mutable(p))
            }
            crate::semantic::ResolvedPattern::Struct { fields, .. } => {
                fields.iter().any(|(_, p)| self.is_pattern_mutable(p))
            }
            crate::semantic::ResolvedPattern::Or(patterns) => {
                patterns.iter().any(|p| self.is_pattern_mutable(p))
            }
            crate::semantic::ResolvedPattern::At { subpattern, .. } => {
                self.is_pattern_mutable(subpattern)
            }
            _ => false,
        }
    }

    /// Compile a pattern into SWC Pat
    pub(crate) fn compile_pattern(&self, pattern: &crate::semantic::ResolvedPattern<'id>) -> Pat {
        match pattern {
            crate::semantic::ResolvedPattern::Identifier { name, .. } => {
                Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(
                        name.to_case(Case::Camel).into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ),
                    type_ann: None,
                })
            }
            crate::semantic::ResolvedPattern::Tuple(patterns) => {
                let elems: Vec<Option<Pat>> = patterns
                    .iter()
                    .map(|p| Some(self.compile_pattern(p)))
                    .collect();
                Pat::Array(swc_ecma_ast::ArrayPat {
                    span: DUMMY_SP,
                    elems,
                    optional: false,
                    type_ann: None,
                })
            }
            crate::semantic::ResolvedPattern::Struct { fields, .. } => {
                let props: Vec<swc_ecma_ast::ObjectPatProp> = fields
                    .iter()
                    .map(|(name, pat)| {
                        let ts_name = name.to_case(Case::Camel);
                        // Check if we can use shorthand syntax { x } instead of { x: x }
                        if let crate::semantic::ResolvedPattern::Identifier { name: binding_name, .. } = pat {
                            let binding_ts_name = binding_name.to_case(Case::Camel);
                            if ts_name == binding_ts_name {
                                // Use shorthand: { x } instead of { x: x }
                                return swc_ecma_ast::ObjectPatProp::Assign(swc_ecma_ast::AssignPatProp {
                                    span: DUMMY_SP,
                                    key: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()).into(),
                                    value: None,
                                });
                            }
                        }
                        // Use full form: { key: value }
                        swc_ecma_ast::ObjectPatProp::KeyValue(swc_ecma_ast::KeyValuePatProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                ts_name.into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(self.compile_pattern(pat)),
                        })
                    })
                    .collect();
                Pat::Object(swc_ecma_ast::ObjectPat {
                    span: DUMMY_SP,
                    props,
                    optional: false,
                    type_ann: None,
                })
            }
            crate::semantic::ResolvedPattern::Wildcard => {
                // Generate unique name to avoid redeclaration errors in TypeScript
                let unique_name = self.unique_wildcard();
                Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                })
            }
            crate::semantic::ResolvedPattern::Or(patterns) => {
                // For or-patterns, just use the first one (TypeScript doesn't support them directly)
                if let Some(first) = patterns.first() {
                    self.compile_pattern(first)
                } else {
                    let unique_name = self.unique_wildcard();
                    Pat::Ident(swc_ecma_ast::BindingIdent {
                        id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                        type_ann: None,
                    })
                }
            }
            crate::semantic::ResolvedPattern::At { name, .. } => {
                Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(
                        name.to_case(Case::Camel).into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ),
                    type_ann: None,
                })
            }
            crate::semantic::ResolvedPattern::Slice { front, middle, back } => {
                // Compile slice pattern to array destructuring
                // [first, rest @ ..] -> [first, ...rest]
                // [first, .., last] -> [first, ..._, last] (we'll use a different approach)
                // [a, b, c] -> [a, b, c]

                let mut elems: Vec<Option<Pat>> = front
                    .iter()
                    .map(|p| Some(self.compile_pattern(p)))
                    .collect();

                // If there's a middle binding (rest @ ..)
                if let Some(rest_id) = middle {
                    // Get the name for the rest binding
                    let rest_name = if let Some(info) = self.module.symbol_table.get(*rest_id) {
                        match info {
                            crate::semantic::SymbolInfo::Variable { name, .. } => name.to_case(Case::Camel),
                            _ => "rest".to_string(),
                        }
                    } else {
                        "rest".to_string()
                    };

                    elems.push(Some(Pat::Rest(swc_ecma_ast::RestPat {
                        span: DUMMY_SP,
                        dot3_token: DUMMY_SP,
                        arg: Box::new(Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(rest_name.into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        })),
                        type_ann: None,
                    })));
                } else if !back.is_empty() {
                    // If there's no named rest but there are back elements,
                    // we need to use a rest placeholder
                    let rest_name = self.unique_wildcard();
                    elems.push(Some(Pat::Rest(swc_ecma_ast::RestPat {
                        span: DUMMY_SP,
                        dot3_token: DUMMY_SP,
                        arg: Box::new(Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(rest_name.into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        })),
                        type_ann: None,
                    })));
                }

                // Add back elements
                // Note: JavaScript doesn't support [first, ..., last] directly,
                // so we'll need to handle this differently in match expressions
                // For now, we add back elements but this will only work correctly
                // when used with explicit length checking
                for p in back {
                    elems.push(Some(self.compile_pattern(p)));
                }

                Pat::Array(swc_ecma_ast::ArrayPat {
                    span: DUMMY_SP,
                    elems,
                    optional: false,
                    type_ann: None,
                })
            }
            crate::semantic::ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern,
            } => {
                // For enum variant patterns, we extract bindings from the inner pattern
                // The tag check is handled in compile_pattern_condition
                use crate::semantic::EnumVariantPattern;

                // Handle Option and Result specially since they have different representations
                match (enum_name.as_str(), variant_name.as_str(), variant_pattern) {
                    // Option<T> is represented as T | null
                    // Some(value) -> just bind the value directly (no destructuring needed)
                    ("Option", "Some", EnumVariantPattern::Tuple(patterns)) => {
                        if let Some(inner_pat) = patterns.first() {
                            self.compile_pattern(inner_pat)
                        } else {
                            let unique_name = self.unique_wildcard();
                            Pat::Ident(swc_ecma_ast::BindingIdent {
                                id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: None,
                            })
                        }
                    }
                    // None has no bindings
                    ("Option", "None", _) => {
                        let unique_name = self.unique_wildcard();
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        })
                    }
                    // Result<T, E> is represented as { ok: true, value: T } | { ok: false, error: E }
                    // Ok(value) -> destructure { value }
                    ("Result", "Ok", EnumVariantPattern::Tuple(patterns)) => {
                        if let Some(inner_pat) = patterns.first() {
                            let inner = self.compile_pattern(inner_pat);
                            // Check if we can use shorthand { value } instead of { value: value }
                            let prop = if let Pat::Ident(swc_ecma_ast::BindingIdent { id, .. }) = &inner {
                                if id.sym.as_ref() == "value" {
                                    swc_ecma_ast::ObjectPatProp::Assign(swc_ecma_ast::AssignPatProp {
                                        span: DUMMY_SP,
                                        key: Ident::new("value".into(), DUMMY_SP, SyntaxContext::empty()).into(),
                                        value: None,
                                    })
                                } else {
                                    swc_ecma_ast::ObjectPatProp::KeyValue(swc_ecma_ast::KeyValuePatProp {
                                        key: swc_ecma_ast::PropName::Ident(IdentName::new("value".into(), DUMMY_SP)),
                                        value: Box::new(inner),
                                    })
                                }
                            } else {
                                swc_ecma_ast::ObjectPatProp::KeyValue(swc_ecma_ast::KeyValuePatProp {
                                    key: swc_ecma_ast::PropName::Ident(IdentName::new("value".into(), DUMMY_SP)),
                                    value: Box::new(inner),
                                })
                            };
                            Pat::Object(swc_ecma_ast::ObjectPat {
                                span: DUMMY_SP,
                                props: vec![prop],
                                optional: false,
                                type_ann: None,
                            })
                        } else {
                            let unique_name = self.unique_wildcard();
                            Pat::Ident(swc_ecma_ast::BindingIdent {
                                id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: None,
                            })
                        }
                    }
                    // Err(error) -> destructure { error }
                    ("Result", "Err", EnumVariantPattern::Tuple(patterns)) => {
                        if let Some(inner_pat) = patterns.first() {
                            let inner = self.compile_pattern(inner_pat);
                            // Check if we can use shorthand { error } instead of { error: error }
                            let prop = if let Pat::Ident(swc_ecma_ast::BindingIdent { id, .. }) = &inner {
                                if id.sym.as_ref() == "error" {
                                    swc_ecma_ast::ObjectPatProp::Assign(swc_ecma_ast::AssignPatProp {
                                        span: DUMMY_SP,
                                        key: Ident::new("error".into(), DUMMY_SP, SyntaxContext::empty()).into(),
                                        value: None,
                                    })
                                } else {
                                    swc_ecma_ast::ObjectPatProp::KeyValue(swc_ecma_ast::KeyValuePatProp {
                                        key: swc_ecma_ast::PropName::Ident(IdentName::new("error".into(), DUMMY_SP)),
                                        value: Box::new(inner),
                                    })
                                }
                            } else {
                                swc_ecma_ast::ObjectPatProp::KeyValue(swc_ecma_ast::KeyValuePatProp {
                                    key: swc_ecma_ast::PropName::Ident(IdentName::new("error".into(), DUMMY_SP)),
                                    value: Box::new(inner),
                                })
                            };
                            Pat::Object(swc_ecma_ast::ObjectPat {
                                span: DUMMY_SP,
                                props: vec![prop],
                                optional: false,
                                type_ann: None,
                            })
                        } else {
                            let unique_name = self.unique_wildcard();
                            Pat::Ident(swc_ecma_ast::BindingIdent {
                                id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: None,
                            })
                        }
                    }
                    // Default handling for other enums
                    (_, _, EnumVariantPattern::Unit) => {
                        // No bindings to extract
                        let unique_name = self.unique_wildcard();
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        })
                    }
                    (_, _, EnumVariantPattern::Tuple(patterns)) => {
                        // Destructure as { 0: a, 1: b } from the enum value
                        let props: Vec<swc_ecma_ast::ObjectPatProp> = patterns
                            .iter()
                            .enumerate()
                            .filter_map(|(idx, pat)| {
                                // Skip wildcards
                                if matches!(pat, crate::semantic::ResolvedPattern::Wildcard) {
                                    return None;
                                }
                                Some(swc_ecma_ast::ObjectPatProp::KeyValue(
                                    swc_ecma_ast::KeyValuePatProp {
                                        key: swc_ecma_ast::PropName::Num(swc_ecma_ast::Number {
                                            span: DUMMY_SP,
                                            value: idx as f64,
                                            raw: None,
                                        }),
                                        value: Box::new(self.compile_pattern(pat)),
                                    },
                                ))
                            })
                            .collect();
                        Pat::Object(swc_ecma_ast::ObjectPat {
                            span: DUMMY_SP,
                            props,
                            optional: false,
                            type_ann: None,
                        })
                    }
                    (_, _, EnumVariantPattern::Struct(fields)) => {
                        // Destructure named fields from the enum value
                        let props: Vec<swc_ecma_ast::ObjectPatProp> = fields
                            .iter()
                            .map(|(name, pat)| {
                                let ts_name = name.to_case(Case::Camel);
                                // Check if we can use shorthand syntax { x } instead of { x: x }
                                if let crate::semantic::ResolvedPattern::Identifier { name: binding_name, .. } = pat {
                                    let binding_ts_name = binding_name.to_case(Case::Camel);
                                    if ts_name == binding_ts_name {
                                        return swc_ecma_ast::ObjectPatProp::Assign(swc_ecma_ast::AssignPatProp {
                                            span: DUMMY_SP,
                                            key: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()).into(),
                                            value: None,
                                        });
                                    }
                                }
                                swc_ecma_ast::ObjectPatProp::KeyValue(
                                    swc_ecma_ast::KeyValuePatProp {
                                        key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                            ts_name.into(),
                                            DUMMY_SP,
                                        )),
                                        value: Box::new(self.compile_pattern(pat)),
                                    },
                                )
                            })
                            .collect();
                        Pat::Object(swc_ecma_ast::ObjectPat {
                            span: DUMMY_SP,
                            props,
                            optional: false,
                            type_ann: None,
                        })
                    }
                }
            }
            _ => {
                // For other patterns, default to a wildcard
                let unique_name = self.unique_wildcard();
                Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                })
            }
        }
    }

    /// Compile a block's statements into a vector of SWC statements
    pub(crate) fn compile_block_stmts(&self, block: &ResolvedBlock<'id>) -> Vec<Stmt> {
        let mut stmts: Vec<Stmt> = block
            .statements
            .iter()
            .flat_map(|stmt| self.compile_stmt(stmt))
            .collect();

        // Add the tail expression as a return statement
        if let Some(tail) = &block.tail_expression {
            stmts.push(Stmt::Return(ReturnStmt {
                span: DUMMY_SP,
                arg: Some(Box::new(self.compile_expr(tail))),
            }));
        }

        stmts
    }

    /// Compile a block into an SWC BlockStmt
    pub(crate) fn compile_block(&self, block: &ResolvedBlock<'id>) -> BlockStmt {
        BlockStmt {
            span: DUMMY_SP,
            stmts: self.compile_block_stmts(block),
            ctxt: SyntaxContext::empty(),
        }
    }
}
