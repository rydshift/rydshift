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
        self.compile_pattern_condition_for_expr(pattern, Expr::Ident(scrutinee.clone()))
    }

    fn compile_pattern_condition_for_expr(
        &self,
        pattern: &ResolvedPattern,
        scrutinee: Expr,
    ) -> Option<Expr> {
        use crate::semantic::{EnumVariantPattern, ResolvedPattern};

        match pattern {
            ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => None,
            ResolvedPattern::At { subpattern, .. } => {
                self.compile_pattern_condition_for_expr(subpattern, scrutinee)
            }
            ResolvedPattern::Literal(lit) => {
                Some(self.eq_expr(scrutinee, self.compile_literal(lit, None)))
            }
            ResolvedPattern::Tuple(patterns) => {
                let mut conditions = vec![self.eq_expr(
                    self.length_expr(scrutinee.clone()),
                    self.number_expr(patterns.len()),
                )];

                for (idx, subpattern) in patterns.iter().enumerate() {
                    if let Some(condition) = self.compile_pattern_condition_for_expr(
                        subpattern,
                        self.index_expr(scrutinee.clone(), idx),
                    ) {
                        conditions.push(condition);
                    }
                }

                self.combine_conditions(BinaryOp::LogicalAnd, conditions)
            }
            ResolvedPattern::TupleStruct { patterns, .. } => {
                let conditions: Vec<_> = patterns
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, subpattern)| {
                        self.compile_pattern_condition_for_expr(
                            subpattern,
                            self.index_expr(scrutinee.clone(), idx),
                        )
                    })
                    .collect();
                self.combine_conditions(BinaryOp::LogicalAnd, conditions)
            }
            ResolvedPattern::Struct { fields, .. } => {
                let conditions: Vec<_> = fields
                    .iter()
                    .filter_map(|(field_name, subpattern)| {
                        self.compile_pattern_condition_for_expr(
                            subpattern,
                            self.field_expr(scrutinee.clone(), field_name),
                        )
                    })
                    .collect();
                self.combine_conditions(BinaryOp::LogicalAnd, conditions)
            }
            ResolvedPattern::Slice {
                front,
                middle,
                back,
            } => {
                let front_len = front.len();
                let back_len = back.len();
                let min_len = front_len + back_len;

                let mut conditions = vec![if middle.is_some() || (front_len > 0 && back_len > 0) {
                    Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::GtEq,
                        left: Box::new(self.length_expr(scrutinee.clone())),
                        right: Box::new(self.number_expr(min_len)),
                    })
                } else {
                    self.eq_expr(
                        self.length_expr(scrutinee.clone()),
                        self.number_expr(front_len),
                    )
                }];

                for (idx, subpattern) in front.iter().enumerate() {
                    if let Some(condition) = self.compile_pattern_condition_for_expr(
                        subpattern,
                        self.index_expr(scrutinee.clone(), idx),
                    ) {
                        conditions.push(condition);
                    }
                }

                for (idx, subpattern) in back.iter().enumerate() {
                    let offset = back_len - idx;
                    let index = Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::Sub,
                        left: Box::new(self.length_expr(scrutinee.clone())),
                        right: Box::new(self.number_expr(offset)),
                    });

                    if let Some(condition) = self.compile_pattern_condition_for_expr(
                        subpattern,
                        Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(scrutinee.clone()),
                            prop: MemberProp::Computed(ComputedPropName {
                                span: DUMMY_SP,
                                expr: Box::new(index),
                            }),
                        }),
                    ) {
                        conditions.push(condition);
                    }
                }

                self.combine_conditions(BinaryOp::LogicalAnd, conditions)
            }
            ResolvedPattern::Or(patterns) => {
                let mut conditions = Vec::new();
                for subpattern in patterns {
                    let Some(condition) =
                        self.compile_pattern_condition_for_expr(subpattern, scrutinee.clone())
                    else {
                        return None;
                    };
                    conditions.push(condition);
                }
                self.combine_conditions(BinaryOp::LogicalOr, conditions)
            }
            ResolvedPattern::Range {
                start,
                end,
                inclusive,
            } => {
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
                        left: Box::new(scrutinee.clone()),
                        right: Box::new(self.compile_expr(start)),
                    })),
                    right: Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: end_op,
                        left: Box::new(scrutinee),
                        right: Box::new(self.compile_expr(end)),
                    })),
                }))
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern,
            } => match (enum_name.as_str(), variant_name.as_str(), variant_pattern) {
                ("Option", "Some", EnumVariantPattern::Tuple(patterns)) => {
                    let mut conditions = vec![Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::NotEqEq,
                        left: Box::new(scrutinee.clone()),
                        right: Box::new(Expr::Lit(Lit::Null(swc_core::ecma::ast::Null {
                            span: DUMMY_SP,
                        }))),
                    })];

                    if let Some(pattern) = patterns.first()
                        && let Some(condition) =
                            self.compile_pattern_condition_for_expr(pattern, scrutinee.clone())
                    {
                        conditions.push(condition);
                    }

                    self.combine_conditions(BinaryOp::LogicalAnd, conditions)
                }
                ("Option", "None", _) => Some(self.eq_expr(
                    scrutinee,
                    Expr::Lit(Lit::Null(swc_core::ecma::ast::Null { span: DUMMY_SP })),
                )),
                ("Result", "Ok", EnumVariantPattern::Tuple(patterns)) => {
                    let mut conditions = vec![self.eq_expr(
                        self.field_expr(scrutinee.clone(), "ok"),
                        Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                            span: DUMMY_SP,
                            value: true,
                        })),
                    )];

                    if let Some(pattern) = patterns.first()
                        && let Some(condition) = self.compile_pattern_condition_for_expr(
                            pattern,
                            self.field_expr(scrutinee.clone(), "value"),
                        )
                    {
                        conditions.push(condition);
                    }

                    self.combine_conditions(BinaryOp::LogicalAnd, conditions)
                }
                ("Result", "Err", EnumVariantPattern::Tuple(patterns)) => {
                    let mut conditions = vec![self.eq_expr(
                        self.field_expr(scrutinee.clone(), "ok"),
                        Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                            span: DUMMY_SP,
                            value: false,
                        })),
                    )];

                    if let Some(pattern) = patterns.first()
                        && let Some(condition) = self.compile_pattern_condition_for_expr(
                            pattern,
                            self.field_expr(scrutinee.clone(), "error"),
                        )
                    {
                        conditions.push(condition);
                    }

                    self.combine_conditions(BinaryOp::LogicalAnd, conditions)
                }
                _ => {
                    let tag_condition = if self.is_simple_enum(enum_name) {
                        self.eq_expr(
                            scrutinee.clone(),
                            Expr::Lit(Lit::Str(Str {
                                span: DUMMY_SP,
                                value: variant_name.clone().into(),
                                raw: None,
                            })),
                        )
                    } else {
                        self.eq_expr(
                            self.field_expr(scrutinee.clone(), "tag"),
                            Expr::Lit(Lit::Str(Str {
                                span: DUMMY_SP,
                                value: variant_name.clone().into(),
                                raw: None,
                            })),
                        )
                    };

                    let mut conditions = vec![tag_condition];

                    match variant_pattern {
                        EnumVariantPattern::Unit => {}
                        EnumVariantPattern::Tuple(patterns) => {
                            for (idx, subpattern) in patterns.iter().enumerate() {
                                if let Some(condition) = self.compile_pattern_condition_for_expr(
                                    subpattern,
                                    self.index_expr(scrutinee.clone(), idx),
                                ) {
                                    conditions.push(condition);
                                }
                            }
                        }
                        EnumVariantPattern::Struct(fields) => {
                            for (field_name, subpattern) in fields {
                                if let Some(condition) = self.compile_pattern_condition_for_expr(
                                    subpattern,
                                    self.field_expr(scrutinee.clone(), field_name),
                                ) {
                                    conditions.push(condition);
                                }
                            }
                        }
                    }

                    self.combine_conditions(BinaryOp::LogicalAnd, conditions)
                }
            },
        }
    }

    fn combine_conditions(&self, op: BinaryOp, conditions: Vec<Expr>) -> Option<Expr> {
        let mut iter = conditions.into_iter();
        let first = iter.next()?;
        Some(iter.fold(first, |left, right| {
            Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op,
                left: Box::new(left),
                right: Box::new(right),
            })
        }))
    }

    fn eq_expr(&self, left: Expr, right: Expr) -> Expr {
        Expr::Bin(BinExpr {
            span: DUMMY_SP,
            op: BinaryOp::EqEqEq,
            left: Box::new(left),
            right: Box::new(right),
        })
    }

    fn number_expr(&self, value: usize) -> Expr {
        Expr::Lit(Lit::Num(swc_core::ecma::ast::Number {
            span: DUMMY_SP,
            value: value as f64,
            raw: None,
        }))
    }

    fn length_expr(&self, target: Expr) -> Expr {
        Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Box::new(target),
            prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
        })
    }

    fn index_expr(&self, target: Expr, idx: usize) -> Expr {
        Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Box::new(target),
            prop: MemberProp::Computed(ComputedPropName {
                span: DUMMY_SP,
                expr: Box::new(self.number_expr(idx)),
            }),
        })
    }

    fn field_expr(&self, target: Expr, field_name: &str) -> Expr {
        Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Box::new(target),
            prop: MemberProp::Ident(IdentName::new(
                field_name.to_case(Case::Camel).into(),
                DUMMY_SP,
            )),
        })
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
                        expr: Box::new(Expr::Lit(swc_core::ecma::ast::Lit::Num(
                            swc_core::ecma::ast::Number {
                                span: DUMMY_SP,
                                value: i as f64,
                                raw: None,
                            },
                        ))),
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
        use crate::semantic::ResolvedPattern;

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
    pub(crate) fn pattern_to_destructuring_pat(&self, pattern: &ResolvedPattern) -> Option<Pat> {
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
