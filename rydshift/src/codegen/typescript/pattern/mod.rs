use crate::codegen::Codegen;
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    BinExpr, BinaryOp, ComputedPropName, Expr, Ident, IdentName, Lit, MemberExpr, MemberProp, Pat,
    PropName, Stmt, Str,
};

use super::TsCodegen;
use crate::semantic::ResolvedPattern;

impl<'a> TsCodegen<'a> {
    /// Generate a condition expression for a pattern match
    /// Returns None for patterns that always match (wildcards, catch-all identifiers)
    pub(crate) fn compile_pattern_condition(
        &self,
        pattern: &ResolvedPattern,
        scrutinee: &Ident,
    ) -> Option<Expr> {
        use crate::semantic::ResolvedPattern;
        match pattern {
            ResolvedPattern::Wildcard => None,          // Always matches
            ResolvedPattern::Identifier { .. } => None, // Always matches (binds to value)
            ResolvedPattern::Literal(lit) => {
                // Compare scrutinee === literal
                let lit_expr = self.compile_literal(lit, None);
                Some(Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::EqEqEq,
                    left: Box::new(Expr::Ident(scrutinee.clone())),
                    right: Box::new(lit_expr),
                }))
            }
            ResolvedPattern::Slice {
                front,
                middle,
                back,
            } => {
                // Generate length condition for slice patterns
                let front_len = front.len();
                let back_len = back.len();
                let min_len = front_len + back_len;

                if middle.is_some() || (front_len > 0 && back_len > 0) {
                    // [first, rest @ ..] or [first, .., last] - min length check
                    Some(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::GtEq,
                        left: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(scrutinee.clone())),
                            prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                        })),
                        right: Box::new(Expr::Lit(Lit::Num(swc_core::ecma::ast::Number {
                            span: DUMMY_SP,
                            value: min_len as f64,
                            raw: None,
                        }))),
                    }))
                } else if front_len > 0 {
                    // [a, b, c] - exact length check
                    Some(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::EqEqEq,
                        left: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(scrutinee.clone())),
                            prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                        })),
                        right: Box::new(Expr::Lit(Lit::Num(swc_core::ecma::ast::Number {
                            span: DUMMY_SP,
                            value: front_len as f64,
                            raw: None,
                        }))),
                    }))
                } else {
                    // [] - empty array check
                    Some(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::EqEqEq,
                        left: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(scrutinee.clone())),
                            prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                        })),
                        right: Box::new(Expr::Lit(Lit::Num(swc_core::ecma::ast::Number {
                            span: DUMMY_SP,
                            value: 0.0,
                            raw: None,
                        }))),
                    }))
                }
            }
            ResolvedPattern::Tuple(patterns) => {
                // Tuple with specific length
                let len = patterns.len();
                Some(Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::EqEqEq,
                    left: Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(scrutinee.clone())),
                        prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                    })),
                    right: Box::new(Expr::Lit(Lit::Num(swc_core::ecma::ast::Number {
                        span: DUMMY_SP,
                        value: len as f64,
                        raw: None,
                    }))),
                }))
            }
            ResolvedPattern::TupleStruct { .. } => {
                // Tuple structs are type-checked statically, no runtime condition needed
                None
            }
            ResolvedPattern::Or(patterns) => {
                // Any of the patterns matches
                let conditions: Vec<_> = patterns
                    .iter()
                    .filter_map(|p| self.compile_pattern_condition(p, scrutinee))
                    .collect();
                if conditions.is_empty() {
                    None
                } else {
                    Some(
                        conditions
                            .into_iter()
                            .reduce(|acc, cond| {
                                Expr::Bin(BinExpr {
                                    span: DUMMY_SP,
                                    op: BinaryOp::LogicalOr,
                                    left: Box::new(acc),
                                    right: Box::new(cond),
                                })
                            })
                            .unwrap(),
                    )
                }
            }
            ResolvedPattern::Range {
                start,
                end,
                inclusive,
            } => {
                // scrutinee >= start && scrutinee <= end (or < for exclusive)
                let start_expr = self.compile_expr(start);
                let end_expr = self.compile_expr(end);
                let end_op = if *inclusive {
                    BinaryOp::LtEq
                } else {
                    BinaryOp::Lt
                };
                Some(Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::LogicalAnd,
                    left: Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::GtEq,
                        left: Box::new(Expr::Ident(scrutinee.clone())),
                        right: Box::new(start_expr),
                    })),
                    right: Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: end_op,
                        left: Box::new(Expr::Ident(scrutinee.clone())),
                        right: Box::new(end_expr),
                    })),
                }))
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern: _,
            } => {
                // Handle Option and Result specially since they have different representations
                match (enum_name.as_str(), variant_name.as_str()) {
                    // Option<T> is represented as T | null
                    ("Option", "Some") => {
                        // __match !== null
                        Some(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::NotEqEq,
                            left: Box::new(Expr::Ident(scrutinee.clone())),
                            right: Box::new(Expr::Lit(Lit::Null(swc_core::ecma::ast::Null {
                                span: DUMMY_SP,
                            }))),
                        }))
                    }
                    ("Option", "None") => {
                        // __match === null
                        Some(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::EqEqEq,
                            left: Box::new(Expr::Ident(scrutinee.clone())),
                            right: Box::new(Expr::Lit(Lit::Null(swc_core::ecma::ast::Null {
                                span: DUMMY_SP,
                            }))),
                        }))
                    }
                    // Result<T, E> is represented as { ok: true, value: T } | { ok: false, error: E }
                    ("Result", "Ok") => {
                        // __match.ok === true
                        Some(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::EqEqEq,
                            left: Box::new(Expr::Member(MemberExpr {
                                span: DUMMY_SP,
                                obj: Box::new(Expr::Ident(scrutinee.clone())),
                                prop: MemberProp::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                            })),
                            right: Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                                span: DUMMY_SP,
                                value: true,
                            }))),
                        }))
                    }
                    ("Result", "Err") => {
                        // __match.ok === false
                        Some(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::EqEqEq,
                            left: Box::new(Expr::Member(MemberExpr {
                                span: DUMMY_SP,
                                obj: Box::new(Expr::Ident(scrutinee.clone())),
                                prop: MemberProp::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                            })),
                            right: Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                                span: DUMMY_SP,
                                value: false,
                            }))),
                        }))
                    }
                    // For user-defined enums, check if it's a simple enum (all unit variants)
                    // Simple enums: __match === "VariantName"
                    // Complex enums: __match.tag === "VariantName"
                    _ => {
                        // Try to determine if this is a simple enum
                        let is_simple_enum = self.is_simple_enum(enum_name);

                        if is_simple_enum {
                            // Simple enum - direct comparison
                            Some(Expr::Bin(BinExpr {
                                span: DUMMY_SP,
                                op: BinaryOp::EqEqEq,
                                left: Box::new(Expr::Ident(scrutinee.clone())),
                                right: Box::new(Expr::Lit(Lit::Str(Str {
                                    span: DUMMY_SP,
                                    value: variant_name.clone().into(),
                                    raw: None,
                                }))),
                            }))
                        } else {
                            // Complex enum - check .tag property
                            Some(Expr::Bin(BinExpr {
                                span: DUMMY_SP,
                                op: BinaryOp::EqEqEq,
                                left: Box::new(Expr::Member(MemberExpr {
                                    span: DUMMY_SP,
                                    obj: Box::new(Expr::Ident(scrutinee.clone())),
                                    prop: MemberProp::Ident(IdentName::new("tag".into(), DUMMY_SP)),
                                })),
                                right: Box::new(Expr::Lit(Lit::Str(Str {
                                    span: DUMMY_SP,
                                    value: variant_name.clone().into(),
                                    raw: None,
                                }))),
                            }))
                        }
                    }
                }
            }
            _ => None, // Struct patterns and others - treat as always matching for now
        }
    }

    /// Generate bindings for slice patterns like [first, .., last]
    /// where we can't use normal destructuring
    pub(crate) fn compile_slice_pattern_bindings(
        &self,
        stmts: &mut Vec<Stmt>,
        front: &[ResolvedPattern],
        back: &[ResolvedPattern],
        scrutinee: &Ident,
    ) {
        // For [first, second, .., second_last, last]:
        // const first = __match[0];
        // const second = __match[1];
        // const second_last = __match[__match.length - 2];
        // const last = __match[__match.length - 1];

        // Generate front element bindings
        for (i, pattern) in front.iter().enumerate() {
            if Self::pattern_has_bindings(pattern) {
                let name = self.compile_pattern(pattern);
                let index_expr = Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(scrutinee.clone())),
                    prop: MemberProp::Computed(ComputedPropName {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Lit(swc_core::ecma::ast::Lit::Num(swc_core::ecma::ast::Number {
                            span: DUMMY_SP,
                            value: i as f64,
                            raw: None,
                        }))),
                    }),
                });
                stmts.push(Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(
                    swc_core::ecma::ast::VarDecl {
                        span: DUMMY_SP,
                        kind: swc_core::ecma::ast::VarDeclKind::Const,
                        declare: false,
                        decls: vec![swc_core::ecma::ast::VarDeclarator {
                            span: DUMMY_SP,
                            name,
                            init: Some(Box::new(index_expr)),
                            definite: false,
                        }],
                        ctxt: SyntaxContext::empty(),
                    },
                ))));
            }
        }

        // Generate back element bindings (from the end)
        let back_len = back.len();
        for (i, pattern) in back.iter().enumerate() {
            if Self::pattern_has_bindings(pattern) {
                let name = self.compile_pattern(pattern);
                let offset = back_len - i;
                // __match[__match.length - offset]
                let index_expr = Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(scrutinee.clone())),
                    prop: MemberProp::Computed(ComputedPropName {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::Sub,
                            left: Box::new(Expr::Member(MemberExpr {
                                span: DUMMY_SP,
                                obj: Box::new(Expr::Ident(scrutinee.clone())),
                                prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                            })),
                            right: Box::new(Expr::Lit(swc_core::ecma::ast::Lit::Num(
                                swc_core::ecma::ast::Number {
                                    span: DUMMY_SP,
                                    value: offset as f64,
                                    raw: None,
                                },
                            ))),
                        })),
                    }),
                });
                stmts.push(Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(
                    swc_core::ecma::ast::VarDecl {
                        span: DUMMY_SP,
                        kind: swc_core::ecma::ast::VarDeclKind::Const,
                        declare: false,
                        decls: vec![swc_core::ecma::ast::VarDeclarator {
                            span: DUMMY_SP,
                            name,
                            init: Some(Box::new(index_expr)),
                            definite: false,
                        }],
                        ctxt: SyntaxContext::empty(),
                    },
                ))));
            }
        }
    }

    /// Check if a pattern has any variable bindings that need to be extracted
    pub(crate) fn pattern_has_bindings(pattern: &ResolvedPattern) -> bool {
        use crate::semantic::{EnumVariantPattern, ResolvedPattern};
        match pattern {
            ResolvedPattern::Identifier { .. } => true,
            ResolvedPattern::Tuple(patterns) => patterns.iter().any(Self::pattern_has_bindings),
            ResolvedPattern::TupleStruct { patterns, .. } => {
                patterns.iter().any(Self::pattern_has_bindings)
            }
            ResolvedPattern::Struct { fields, .. } => {
                fields.iter().any(|(_, p)| Self::pattern_has_bindings(p))
            }
            ResolvedPattern::Wildcard => false,
            ResolvedPattern::Literal(_) => false,
            ResolvedPattern::Or(patterns) => patterns.iter().any(Self::pattern_has_bindings),
            ResolvedPattern::At { .. } => true,
            ResolvedPattern::Range { .. } => false,
            ResolvedPattern::Slice {
                front,
                middle,
                back,
            } => {
                front.iter().any(Self::pattern_has_bindings)
                    || middle.is_some() // middle is a SymbolId, so any value means a binding exists
                    || back.iter().any(Self::pattern_has_bindings)
            }
            ResolvedPattern::EnumVariant {
                variant_pattern, ..
            } => match variant_pattern {
                EnumVariantPattern::Unit => false,
                EnumVariantPattern::Tuple(patterns) => {
                    patterns.iter().any(Self::pattern_has_bindings)
                }
                EnumVariantPattern::Struct(fields) => {
                    fields.iter().any(|(_, p)| Self::pattern_has_bindings(p))
                }
            },
        }
    }
    /// Compile a pattern with type annotation for closure parameters
    pub(crate) fn compile_pattern_with_type(
        &self,
        pattern: &ResolvedPattern,
        type_compiler: &crate::codegen::typescript::types::TypeCompiler,
    ) -> Pat {
        use crate::registry::{ResolvedType, SymbolInfo};
use crate::semantic::{ResolvedPattern};

        match pattern {
            ResolvedPattern::Identifier { name, id, .. } => {
                // Look up the type from the symbol table
                let type_ann = if let Some(SymbolInfo::Variable { ty, .. }) =
                    self.module.symbol_table.get(*id)
                {
                    // Only add type annotation if we have a concrete type (not Unknown)
                    if !matches!(ty, ResolvedType::Unknown) {
                        let ts_type = type_compiler.compile(ty);
                        Some(Box::new(swc_core::ecma::ast::TsTypeAnn {
                            span: DUMMY_SP,
                            type_ann: Box::new(ts_type),
                        }))
                    } else {
                        None
                    }
                } else {
                    None
                };

                Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: Ident::new(
                        name.to_case(Case::Camel).into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ),
                    type_ann,
                })
            }
            ResolvedPattern::Tuple(patterns) => {
                let elems: Vec<Option<Pat>> = patterns
                    .iter()
                    .map(|p| Some(self.compile_pattern_with_type(p, type_compiler)))
                    .collect();
                Pat::Array(swc_core::ecma::ast::ArrayPat {
                    span: DUMMY_SP,
                    elems,
                    optional: false,
                    type_ann: None,
                })
            }
            ResolvedPattern::TupleStruct { .. } => {
                // Use the regular compile_pattern which handles TupleStruct with type annotation
                self.compile_pattern(pattern)
            }
            ResolvedPattern::Wildcard => {
                let unique_name = self.unique_wildcard();
                Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                })
            }
            // For other patterns, fall back to regular pattern compilation
            _ => self.compile_pattern(pattern),
        }
    }
    /// Convert a pattern to a destructuring Pat, returning None if the pattern
    /// cannot or should not be destructured (e.g., literals, ranges)
    pub(crate) fn pattern_to_destructuring_pat(
        &self,
        pattern: &ResolvedPattern,
    ) -> Option<Pat> {
        match pattern {
            // Patterns that can be destructured
            ResolvedPattern::Identifier { .. }
            | ResolvedPattern::Tuple(_)
            | ResolvedPattern::TupleStruct { .. }
            | ResolvedPattern::Struct { .. }
            | ResolvedPattern::Slice { .. }
            | ResolvedPattern::At { .. } => Some(self.compile_pattern(pattern)),
            // Patterns that cannot/should not be destructured
            ResolvedPattern::Wildcard
            | ResolvedPattern::Literal(_)
            | ResolvedPattern::Range { .. }
            | ResolvedPattern::Or(_)
            | ResolvedPattern::EnumVariant { .. } => None,
        }
    }

    /// Converts a ResolvedPattern to a TypeScript destructuring pattern (Pat)
    pub(crate) fn compile_pattern(&self, pattern: &ResolvedPattern) -> Pat {
        match pattern {
            ResolvedPattern::Identifier { name, .. } => {
                let ts_name = if name.starts_with('_') {
                    name.clone()
                } else {
                    name.to_case(Case::Camel)
                };
                Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                })
            }
            ResolvedPattern::Tuple(elements) => {
                let elem_pats: Vec<Option<Pat>> = elements
                    .iter()
                    .map(|p| self.compile_pattern(p).into())
                    .collect();
                Pat::Array(swc_core::ecma::ast::ArrayPat {
                    span: DUMMY_SP,
                    elems: elem_pats,
                    optional: false,
                    type_ann: None,
                })
            }
            ResolvedPattern::TupleStruct {
                struct_name,
                patterns,
            } => {
                // Tuple struct pattern: Point(x, y) -> { 0: x, 1: y }: Point
                let props: Vec<swc_core::ecma::ast::ObjectPatProp> = patterns
                    .iter()
                    .enumerate()
                    .map(|(idx, p)| {
                        let inner_pat = self.compile_pattern(p);
                        swc_core::ecma::ast::ObjectPatProp::KeyValue(swc_core::ecma::ast::KeyValuePatProp {
                            key: PropName::Computed(ComputedPropName {
                                span: DUMMY_SP,
                                expr: Box::new(Expr::Lit(Lit::Num(swc_core::ecma::ast::Number {
                                    span: DUMMY_SP,
                                    value: idx as f64,
                                    raw: None,
                                }))),
                            }),
                            value: Box::new(inner_pat),
                        })
                    })
                    .collect();
                Pat::Object(swc_core::ecma::ast::ObjectPat {
                    span: DUMMY_SP,
                    props,
                    optional: false,
                    type_ann: Some(Box::new(swc_core::ecma::ast::TsTypeAnn {
                        span: DUMMY_SP,
                        type_ann: Box::new(swc_core::ecma::ast::TsType::TsTypeRef(
                            swc_core::ecma::ast::TsTypeRef {
                                span: DUMMY_SP,
                                type_name: swc_core::ecma::ast::TsEntityName::Ident(Ident::new(
                                    struct_name.clone().into(),
                                    DUMMY_SP,
                                    SyntaxContext::empty(),
                                )),
                                type_params: None,
                            },
                        )),
                    })),
                })
            }
            ResolvedPattern::Struct { fields, .. } => {
                let props: Vec<swc_core::ecma::ast::ObjectPatProp> = fields
                    .iter()
                    .map(|(field_name, subpattern)| {
                        let ts_field_name = field_name.to_case(Case::Camel);

                        // Check if we can use shorthand syntax { x } instead of { x: x }
                        if let ResolvedPattern::Identifier {
                            name: binding_name, ..
                        } = subpattern
                        {
                            let binding_ts_name = if binding_name.starts_with('_') {
                                binding_name.clone()
                            } else {
                                binding_name.to_case(Case::Camel)
                            };
                            if ts_field_name == binding_ts_name {
                                // Use shorthand: { x } instead of { x: x }
                                return swc_core::ecma::ast::ObjectPatProp::Assign(
                                    swc_core::ecma::ast::AssignPatProp {
                                        span: DUMMY_SP,
                                        key: Ident::new(
                                            ts_field_name.into(),
                                            DUMMY_SP,
                                            SyntaxContext::empty(),
                                        )
                                        .into(),
                                        value: None,
                                    },
                                );
                            }
                        }

                        let value_pat = self.compile_pattern(subpattern);
                        swc_core::ecma::ast::ObjectPatProp::KeyValue(
                            swc_core::ecma::ast::KeyValuePatProp {
                                key: PropName::Ident(swc_core::ecma::ast::IdentName::new(
                                    ts_field_name.into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(value_pat),
                            },
                        )
                    })
                    .collect();
                Pat::Object(swc_core::ecma::ast::ObjectPat {
                    span: DUMMY_SP,
                    props,
                    optional: false,
                    type_ann: None,
                })
            }
            ResolvedPattern::Wildcard => {
                // Use unique wildcard name to avoid invalid bare `_` identifier
                let unique_name = self.unique_wildcard();
                Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                })
            }
            ResolvedPattern::At { name, .. } => {
                // For @ patterns, just use the name
                let ts_name = if name.starts_with('_') {
                    name.clone()
                } else {
                    name.to_case(Case::Camel)
                };
                Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                })
            }
            ResolvedPattern::Slice { front, middle, .. } => {
                let mut elem_pats: Vec<Option<Pat>> = front
                    .iter()
                    .map(|p| Some(self.compile_pattern(p)))
                    .collect();

                // Add rest element if there's a middle binding
                if let Some(rest_id) = middle
                    && let Some(crate::registry::SymbolInfo::Variable { name, .. }) =
                        self.module.symbol_table.get(*rest_id)
                {
                    let ts_name = if name.starts_with('_') {
                        name.clone()
                    } else {
                        name.to_case(Case::Camel)
                    };
                    elem_pats.push(Some(Pat::Rest(swc_core::ecma::ast::RestPat {
                        span: DUMMY_SP,
                        dot3_token: DUMMY_SP,
                        arg: Box::new(Pat::Ident(swc_core::ecma::ast::BindingIdent {
                            id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        })),
                        type_ann: None,
                    })));
                }

                Pat::Array(swc_core::ecma::ast::ArrayPat {
                    span: DUMMY_SP,
                    elems: elem_pats,
                    optional: false,
                    type_ann: None,
                })
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name: _,
                variant_pattern,
            } => {
                use crate::semantic::EnumVariantPattern;
                match variant_pattern {
                    EnumVariantPattern::Unit => {
                        // Unit variant doesn't need destructuring
                        Pat::Ident(swc_core::ecma::ast::BindingIdent {
                            id: Ident::new(
                                self.unique_wildcard().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            type_ann: None,
                        })
                    }
                    EnumVariantPattern::Tuple(patterns) => {
                        // For Option/Result, the value is directly accessible
                        // For other enums, tuple fields are accessed by index (0, 1, etc.)
                        if enum_name == "Option" {
                            // Option::Some(x) -> destructure directly
                            if patterns.len() == 1 {
                                self.compile_pattern(&patterns[0])
                            } else {
                                let elem_pats: Vec<Option<Pat>> = patterns
                                    .iter()
                                    .map(|p| Some(self.compile_pattern(p)))
                                    .collect();
                                Pat::Array(swc_core::ecma::ast::ArrayPat {
                                    span: DUMMY_SP,
                                    elems: elem_pats,
                                    optional: false,
                                    type_ann: None,
                                })
                            }
                        } else if enum_name == "Result" {
                            // Result::Ok(x) or Result::Err(e) -> destructure .value or .error
                            if patterns.len() == 1 {
                                self.compile_pattern(&patterns[0])
                            } else {
                                let elem_pats: Vec<Option<Pat>> = patterns
                                    .iter()
                                    .map(|p| Some(self.compile_pattern(p)))
                                    .collect();
                                Pat::Array(swc_core::ecma::ast::ArrayPat {
                                    span: DUMMY_SP,
                                    elems: elem_pats,
                                    optional: false,
                                    type_ann: None,
                                })
                            }
                        } else {
                            // User-defined enum tuple variant: { tag, 0: x, 1: y }
                            // Destructure numeric fields directly from the object
                            let props: Vec<swc_core::ecma::ast::ObjectPatProp> = patterns
                                .iter()
                                .enumerate()
                                .map(|(idx, p)| {
                                    let inner_pat = self.compile_pattern(p);
                                    swc_core::ecma::ast::ObjectPatProp::KeyValue(
                                        swc_core::ecma::ast::KeyValuePatProp {
                                            key: PropName::Computed(ComputedPropName {
                                                span: DUMMY_SP,
                                                expr: Box::new(Expr::Lit(Lit::Num(
                                                    swc_core::ecma::ast::Number {
                                                        span: DUMMY_SP,
                                                        value: idx as f64,
                                                        raw: None,
                                                    },
                                                ))),
                                            }),
                                            value: Box::new(inner_pat),
                                        },
                                    )
                                })
                                .collect();
                            Pat::Object(swc_core::ecma::ast::ObjectPat {
                                span: DUMMY_SP,
                                props,
                                optional: false,
                                type_ann: None,
                            })
                        }
                    }
                    EnumVariantPattern::Struct(fields) => {
                        // Struct variant: Message::Move { x, y } -> { x, y }
                        // Fields are directly on the variant object, not nested
                        let props: Vec<swc_core::ecma::ast::ObjectPatProp> = fields
                            .iter()
                            .map(|(field_name, subpattern)| {
                                let ts_field_name = field_name.to_case(Case::Camel);

                                // Check if we can use shorthand syntax { x } instead of { x: x }
                                if let ResolvedPattern::Identifier {
                                    name: binding_name, ..
                                } = subpattern
                                {
                                    let binding_ts_name = if binding_name.starts_with('_') {
                                        binding_name.clone()
                                    } else {
                                        binding_name.to_case(Case::Camel)
                                    };
                                    if ts_field_name == binding_ts_name {
                                        return swc_core::ecma::ast::ObjectPatProp::Assign(
                                            swc_core::ecma::ast::AssignPatProp {
                                                span: DUMMY_SP,
                                                key: Ident::new(
                                                    ts_field_name.into(),
                                                    DUMMY_SP,
                                                    SyntaxContext::empty(),
                                                )
                                                .into(),
                                                value: None,
                                            },
                                        );
                                    }
                                }

                                let value_pat = self.compile_pattern(subpattern);
                                swc_core::ecma::ast::ObjectPatProp::KeyValue(
                                    swc_core::ecma::ast::KeyValuePatProp {
                                        key: PropName::Ident(swc_core::ecma::ast::IdentName::new(
                                            ts_field_name.into(),
                                            DUMMY_SP,
                                        )),
                                        value: Box::new(value_pat),
                                    },
                                )
                            })
                            .collect();

                        // Fields are directly on the variant object
                        Pat::Object(swc_core::ecma::ast::ObjectPat {
                            span: DUMMY_SP,
                            props,
                            optional: false,
                            type_ann: None,
                        })
                    }
                }
            }
            // Other patterns (literal, range) cannot be directly converted to Pat.
            // These should ideally be handled by guards or further decomposition in match statements.
            _ => {
                // For now, return a wildcard pattern to avoid compilation errors,
                // but this indicates a potential loss of information for pattern matching
                Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: Ident::new(
                        self.unique_wildcard().into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ),
                    type_ann: None,
                })
            }
        }
    }
}
