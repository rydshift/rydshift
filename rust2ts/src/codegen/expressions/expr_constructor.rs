use crate::codegen::types::TypeCompiler;
use crate::semantic::{GenericParam, GenericType, ResolvedExpression, ResolvedType};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{ArrayLit, BinExpr, BinaryOp, CallExpr, Callee, Expr, ExprOrSpread, Ident, IdentName, Lit, MemberExpr, MemberProp, Number, Str, TsTypeParamInstantiation};
use super::Codegen;

impl<'a, 'id> Codegen<'a, 'id> {
    /// Extract type arguments from a resolved type for use in generic constructors
    fn extract_type_args(&self, resolved_type: &ResolvedType<'id>) -> Option<Box<TsTypeParamInstantiation>> {
        if let ResolvedType::Generic(GenericType { params, .. }) = resolved_type {
            let type_compiler = TypeCompiler::new();
            let types: Vec<Box<swc_ecma_ast::TsType>> = params
                .iter()
                .filter_map(|p| {
                    if let GenericParam::Type(t) = p {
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
        args: &[ResolvedExpression<'id>],
        resolved_type: &ResolvedType<'id>,
    ) -> Expr {
    match (type_name, method_name) {
        // Vec::new() -> []
        ("Vec", "new") | ("Vec", "default") => Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems: vec![],
        }),
        // Vec::with_capacity(n) -> []
        ("Vec", "with_capacity") => Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems: vec![],
        }),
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
        // HashMap::new(), BTreeMap::new() -> new Map<K, V>()
        ("HashMap" | "BTreeMap", "new" | "default") => Expr::New(swc_ecma_ast::NewExpr {
            span: DUMMY_SP,
            callee: Box::new(Expr::Ident(Ident::new(
                "Map".into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))),
            args: Some(vec![]),
            type_args: self.extract_type_args(resolved_type),
            ctxt: SyntaxContext::empty(),
        }),
        // HashMap::from([...]), BTreeMap::from([...]) -> new Map<K, V>([...])
        ("HashMap" | "BTreeMap", "from") => {
            let map_args = if let Some(arg) = args.first() {
                vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(self.compile_expr(arg)),
                }]
            } else {
                vec![]
            };
            Expr::New(swc_ecma_ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Map".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(map_args),
                type_args: self.extract_type_args(resolved_type),
                ctxt: SyntaxContext::empty(),
            })
        }
        // HashSet::new(), BTreeSet::new() -> new Set<T>()
        ("HashSet" | "BTreeSet", "new" | "default") => Expr::New(swc_ecma_ast::NewExpr {
            span: DUMMY_SP,
            callee: Box::new(Expr::Ident(Ident::new(
                "Set".into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))),
            args: Some(vec![]),
            type_args: self.extract_type_args(resolved_type),
            ctxt: SyntaxContext::empty(),
        }),
        // VecDeque::new() -> []
        ("VecDeque" | "LinkedList" | "BinaryHeap", "new" | "default") => Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems: vec![],
        }),
        // VecDeque::from(array) -> [...array] or just array if it's already an array literal
        ("VecDeque" | "LinkedList" | "BinaryHeap" | "Vec", "from") => {
            if let Some(arg) = args.first() {
                // Just pass through - the array is already an array
                self.compile_expr(arg)
            } else {
                Expr::Array(ArrayLit {
                    span: DUMMY_SP,
                    elems: vec![],
                })
            }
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
        ("SystemTime", "now") => Expr::New(swc_ecma_ast::NewExpr {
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
        ("SystemTime", "UNIX_EPOCH") => Expr::New(swc_ecma_ast::NewExpr {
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
}}
