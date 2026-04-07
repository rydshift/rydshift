use crate::codegen::Codegen;
use super::TsCodegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{GenericParam, GenericType, ResolvedType};
use crate::semantic::ResolvedExpression;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    BinExpr, BinaryOp, CallExpr, Callee, Expr, ExprOrSpread, Ident, IdentName, Lit,
    MemberExpr, MemberProp, Number, Str, TsTypeParamInstantiation,
};

impl<'a> TsCodegen<'a> {
    /// Extract type arguments from a resolved type for use in generic constructors
    fn extract_type_args(
        &self,
        resolved_type: &ResolvedType,
    ) -> Option<Box<TsTypeParamInstantiation>> {
        if let ResolvedType::Generic(GenericType { params, .. }) = resolved_type {
            let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
            let types: Vec<Box<swc_core::ecma::ast::TsType>> = params
                .iter()
                .filter_map(|p| {
                    if let GenericParam::Type(t) = p {
                        if *t == ResolvedType::Unknown {
                            return None;
                        }
                        Some(Box::new(type_compiler.compile(t)))
                    } else {
                        None
                    }
                })
                .collect();

            if !types.is_empty() {
                return Some(Box::new(TsTypeParamInstantiation {
                    span: DUMMY_SP,
                    params: types,
                }));
            }
        }
        None
    }

    /// Compile standard library type constructor
    pub(crate) fn compile_std_type_constructor(
        &self,
        type_name: &str,
        method_name: &str,
        args: &[ResolvedExpression],
        resolved_type: &ResolvedType,
    ) -> Expr {
        match (type_name, method_name) {
            // Vec::new() -> Vec.new<T>()
            ("Vec", "new") | ("Vec", "default") => {
                self.shim_tracker().mark_used(ShimType::Vec);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "Vec".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // Vec::with_capacity(n) -> Vec.new<T>() (capacity is ignored in TS)
            ("Vec", "with_capacity") => {
                self.shim_tracker().mark_used(ShimType::Vec);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "Vec".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // String::new() -> ""
            ("String", "new") | ("String", "default") => Expr::Lit(Lit::Str(Str {
                span: DUMMY_SP,
                value: "".into(),
                raw: None,
            })),
            // String::from(s) -> s
            ("String", "from") => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "".into(),
                        raw: None,
                    }))
                }
            }
            // HashMap::new() -> HashMap.new<K, V>()
            ("HashMap", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::HashMap);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "HashMap".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // BTreeMap::new() -> BTreeMap.new<K, V>()
            ("BTreeMap", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::BTreeMap);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "BTreeMap".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // HashSet::new() -> HashSet.new<T>()
            ("HashSet", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::HashSet);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "HashSet".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // BTreeSet::new() -> BTreeSet.new<T>()
            ("BTreeSet", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::BTreeSet);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "BTreeSet".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // VecDeque::new() -> VecDeque.new<T>()
            ("VecDeque", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::VecDeque);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "VecDeque".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // LinkedList::new() -> LinkedList.new<T>()
            ("LinkedList", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::LinkedList);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "LinkedList".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // BinaryHeap::new() -> BinaryHeap.new<T>()
            ("BinaryHeap", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::BinaryHeap);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "BinaryHeap".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("new".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // Vec::from(array) -> Vec.from<T>(array)
            ("Vec", "from") => {
                self.shim_tracker().mark_used(ShimType::Vec);
                let from_args = if let Some(arg) = args.first() {
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(self.compile_expr(arg)),
                    }]
                } else {
                    vec![]
                };
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "Vec".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("from".into(), DUMMY_SP)),
                    }))),
                    args: from_args,
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // VecDeque::from(array) -> VecDeque.from<T>(array) - but VecDeque doesn't have from, use constructor
            ("VecDeque", "from") => {
                self.shim_tracker().mark_used(ShimType::VecDeque);
                let from_args = if let Some(arg) = args.first() {
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(self.compile_expr(arg)),
                    }]
                } else {
                    vec![]
                };
                // VecDeque constructor takes an array
                Expr::New(swc_core::ecma::ast::NewExpr {
                    span: DUMMY_SP,
                    callee: Box::new(Expr::Ident(Ident::new(
                        "VecDeque".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    args: Some(from_args),
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // LinkedList::from(array) -> new LinkedList<T>(array)
            ("LinkedList", "from") => {
                self.shim_tracker().mark_used(ShimType::LinkedList);
                let from_args = if let Some(arg) = args.first() {
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(self.compile_expr(arg)),
                    }]
                } else {
                    vec![]
                };
                Expr::New(swc_core::ecma::ast::NewExpr {
                    span: DUMMY_SP,
                    callee: Box::new(Expr::Ident(Ident::new(
                        "LinkedList".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    args: Some(from_args),
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // BinaryHeap::from(array) -> new BinaryHeap<T>(array)
            ("BinaryHeap", "from") => {
                self.shim_tracker().mark_used(ShimType::BinaryHeap);
                let from_args = if let Some(arg) = args.first() {
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(self.compile_expr(arg)),
                    }]
                } else {
                    vec![]
                };
                Expr::New(swc_core::ecma::ast::NewExpr {
                    span: DUMMY_SP,
                    callee: Box::new(Expr::Ident(Ident::new(
                        "BinaryHeap".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    args: Some(from_args),
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // HashMap::from(entries) -> new HashMap<K, V>(entries)
            ("HashMap", "from") => {
                self.shim_tracker().mark_used(ShimType::HashMap);
                let from_args = if let Some(arg) = args.first() {
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(self.compile_expr(arg)),
                    }]
                } else {
                    vec![]
                };
                Expr::New(swc_core::ecma::ast::NewExpr {
                    span: DUMMY_SP,
                    callee: Box::new(Expr::Ident(Ident::new(
                        "HashMap".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    args: Some(from_args),
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // BTreeMap::from(entries) -> new BTreeMap<K, V>(entries)
            ("BTreeMap", "from") => {
                self.shim_tracker().mark_used(ShimType::BTreeMap);
                let from_args = if let Some(arg) = args.first() {
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(self.compile_expr(arg)),
                    }]
                } else {
                    vec![]
                };
                Expr::New(swc_core::ecma::ast::NewExpr {
                    span: DUMMY_SP,
                    callee: Box::new(Expr::Ident(Ident::new(
                        "BTreeMap".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    args: Some(from_args),
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // HashSet::from(values) -> new HashSet<T>(values)
            ("HashSet", "from") => {
                self.shim_tracker().mark_used(ShimType::HashSet);
                let from_args = if let Some(arg) = args.first() {
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(self.compile_expr(arg)),
                    }]
                } else {
                    vec![]
                };
                Expr::New(swc_core::ecma::ast::NewExpr {
                    span: DUMMY_SP,
                    callee: Box::new(Expr::Ident(Ident::new(
                        "HashSet".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    args: Some(from_args),
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // BTreeSet::from(values) -> new BTreeSet<T>(values)
            ("BTreeSet", "from") => {
                self.shim_tracker().mark_used(ShimType::BTreeSet);
                let from_args = if let Some(arg) = args.first() {
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(self.compile_expr(arg)),
                    }]
                } else {
                    vec![]
                };
                Expr::New(swc_core::ecma::ast::NewExpr {
                    span: DUMMY_SP,
                    callee: Box::new(Expr::Ident(Ident::new(
                        "BTreeSet".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    args: Some(from_args),
                    type_args: self.extract_type_args(resolved_type),
                    ctxt: SyntaxContext::empty(),
                })
            }
            // Instant::now() -> Date.now()
            ("Instant", "now") => Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(Ident::new(
                        "Date".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    prop: MemberProp::Ident(IdentName::new("now".into(), DUMMY_SP)),
                }))),
                args: vec![],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),
            // SystemTime::now() -> new Date()
            ("SystemTime", "now") => Expr::New(swc_core::ecma::ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Date".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),
            // SystemTime::UNIX_EPOCH -> new Date(0)
            ("SystemTime", "UNIX_EPOCH") => Expr::New(swc_core::ecma::ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Date".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: 0.0,
                        raw: None,
                    }))),
                }]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),
            // Duration methods
            ("Duration", "as_secs") => {
                // For a duration from date subtraction, convert ms to seconds
                if let Some(arg) = args.first() {
                    Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::Div,
                        left: Box::new(self.compile_expr(arg)),
                        right: Box::new(Expr::Lit(Lit::Num(Number {
                            span: DUMMY_SP,
                            value: 1000.0,
                            raw: None,
                        }))),
                    })
                } else {
                    self.undefined_expr()
                }
            }
            // PhantomData - just return undefined (it's a zero-sized type marker)
            ("PhantomData", _) => self.undefined_expr(),
            // Box::new(value), Rc::new(value), Arc::new(value) -> value
            ("Box" | "Rc" | "Arc" | "RefCell" | "Cell", "new") => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                }
            }
            // Mutex::new(value), RwLock::new(value) -> { value, locked: false }
            ("Mutex" | "RwLock", "new") => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                }
            }
            // Primitives::from(value) -> value or BigInt(value)
            ("i64" | "u64" | "i128" | "u128", "from") => {
                if let Some(arg) = args.first() {
                    // Wrap in BigInt(...)
                    Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                            "BigInt".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )))),
                        args: vec![ExprOrSpread {
                            spread: None,
                            expr: Box::new(self.compile_expr(arg)),
                        }],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
                    })
                } else {
                    self.undefined_expr()
                }
            }
            // Other primitives::from(value) -> value
            (
                "i8" | "i16" | "i32" | "u8" | "u16" | "u32" | "usize" | "isize" | "f32" | "f64"
                | "bool" | "char",
                "from",
            ) => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                }
            }
            // Default: return undefined (shouldn't happen)
            _ => self.undefined_expr(),
        }
    }
}
