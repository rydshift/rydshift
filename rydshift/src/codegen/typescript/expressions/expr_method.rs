use super::TsCodegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::semantic::{ResolvedExpression, ResolvedType};
use convert_case::{Case, Casing};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{
    ArrayLit, ArrowExpr, BinExpr, BinaryOp, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, CondExpr,
    Expr, ExprOrSpread, Ident, IdentName, Lit, MemberExpr, MemberProp, Number, ObjectLit,
    ParenExpr, Pat, PropOrSpread, ReturnStmt, Stmt, Str, UnaryExpr, UnaryOp, VarDecl, VarDeclKind,
    VarDeclarator,
};

/// JavaScript method names used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsMethod {
    // String methods
    ToLowerCase,
    ToUpperCase,
    Trim,
    TrimStart,
    TrimEnd,
    StartsWith,
    EndsWith,
    Includes,
    Replace,
    Split,
    // Array methods
    Push,
    Pop,
    Map,
    Filter,
    Find,
    ForEach,
    Some,
    Every,
    Reverse,
    Sort,
    Join,
    Concat,
    Flat,
    Slice,
    Reduce,
    Shift,
    Unshift,
    // Collection methods
    Has,
    Get,
    Set,
    Add,
    Delete,
    Clear,
    // Time methods
    GetTime,
    Now,
    // Math methods
    Floor,
}

impl JsMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ToLowerCase => "toLowerCase",
            Self::ToUpperCase => "toUpperCase",
            Self::Trim => "trim",
            Self::TrimStart => "trimStart",
            Self::TrimEnd => "trimEnd",
            Self::StartsWith => "startsWith",
            Self::EndsWith => "endsWith",
            Self::Includes => "includes",
            Self::Replace => "replace",
            Self::Split => "split",
            Self::Push => "push",
            Self::Pop => "pop",
            Self::Map => "map",
            Self::Filter => "filter",
            Self::Find => "find",
            Self::ForEach => "forEach",
            Self::Some => "some",
            Self::Every => "every",
            Self::Reverse => "reverse",
            Self::Sort => "sort",
            Self::Join => "join",
            Self::Concat => "concat",
            Self::Flat => "flat",
            Self::Slice => "slice",
            Self::Reduce => "reduce",
            Self::Shift => "shift",
            Self::Unshift => "unshift",
            Self::Has => "has",
            Self::Get => "get",
            Self::Set => "set",
            Self::Add => "add",
            Self::Delete => "delete",
            Self::Clear => "clear",
            Self::GetTime => "getTime",
            Self::Now => "now",
            Self::Floor => "floor",
        }
    }
}

/// JavaScript property names used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsProperty {
    Length,
    Ok,
    Error,
    Value,
    Tag,
}

impl JsProperty {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Ok => "ok",
            Self::Error => "error",
            Self::Value => "value",
            Self::Tag => "tag",
        }
    }
}

/// JavaScript global identifiers used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsGlobal {
    Date,
    Math,
    Number,
    StructuredClone,
}

impl JsGlobal {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Date => "Date",
            Self::Math => "Math",
            Self::Number => "Number",
            Self::StructuredClone => "structuredClone",
        }
    }
}

/// Internal variable names used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InternalVar {
    TempN,
    TempRes,
    TempA,
    TempB,
    TempV,
    TempI,
}

impl InternalVar {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TempN => "__n",
            Self::TempRes => "__res",
            Self::TempA => "__a",
            Self::TempB => "__b",
            Self::TempV => "__v",
            Self::TempI => "__i",
        }
    }
}

/// Error tag strings used in generated code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorTag {
    ParseIntError,
}

impl ErrorTag {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ParseIntError => "ParseIntError",
        }
    }
}

/// Rust methods that pass through unchanged (no-op in JS)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassthroughMethod {
    Collect,
    Cloned,
    Copied,
    ToString,
    Into,
    From,
    Unwrap,
    AsMillis,
}

impl PassthroughMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "collect" => Some(Self::Collect),
            "cloned" => Some(Self::Cloned),
            "copied" => Some(Self::Copied),
            "to_string" => Some(Self::ToString),
            "into" => Some(Self::Into),
            "from" => Some(Self::From),
            "unwrap" => Some(Self::Unwrap),
            "as_millis" => Some(Self::AsMillis),
            _ => None,
        }
    }
}

/// Methods that map directly from Rust name to a different JS name
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenamedMethod {
    // String methods
    ToLowercase,
    ToUppercase,
    Trim,
    TrimStart,
    TrimEnd,
    StartsWith,
    EndsWith,
    Contains,
    Replace,
    Split,
    // Array methods
    Push,
    Pop,
    Map,
    Filter,
    Find,
    ForEach,
    Any,
    All,
    Reverse,
    Sort,
    Join,
    Concat,
    Flatten,
    Skip,
    // Collection methods
    Get,
    Remove,
    Clear,
}

impl RenamedMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "to_lowercase" => Some(Self::ToLowercase),
            "to_uppercase" => Some(Self::ToUppercase),
            "trim" => Some(Self::Trim),
            "trim_start" => Some(Self::TrimStart),
            "trim_end" => Some(Self::TrimEnd),
            "starts_with" => Some(Self::StartsWith),
            "ends_with" => Some(Self::EndsWith),
            "contains" => Some(Self::Contains),
            "replace" => Some(Self::Replace),
            "split" => Some(Self::Split),
            "push" => Some(Self::Push),
            "pop" => Some(Self::Pop),
            "map" => Some(Self::Map),
            "filter" => Some(Self::Filter),
            "find" => Some(Self::Find),
            "for_each" => Some(Self::ForEach),
            "any" => Some(Self::Any),
            "all" => Some(Self::All),
            "reverse" => Some(Self::Reverse),
            "sort" => Some(Self::Sort),
            "join" => Some(Self::Join),
            "concat" | "chain" => Some(Self::Concat),
            "flatten" => Some(Self::Flatten),
            "skip" => Some(Self::Skip),
            "get" => Some(Self::Get),
            "remove" => Some(Self::Remove),
            "clear" => Some(Self::Clear),
            _ => None,
        }
    }

    pub fn js_method(&self) -> JsMethod {
        match self {
            Self::ToLowercase => JsMethod::ToLowerCase,
            Self::ToUppercase => JsMethod::ToUpperCase,
            Self::Trim => JsMethod::Trim,
            Self::TrimStart => JsMethod::TrimStart,
            Self::TrimEnd => JsMethod::TrimEnd,
            Self::StartsWith => JsMethod::StartsWith,
            Self::EndsWith => JsMethod::EndsWith,
            Self::Contains => JsMethod::Includes,
            Self::Replace => JsMethod::Replace,
            Self::Split => JsMethod::Split,
            Self::Push => JsMethod::Push,
            Self::Pop => JsMethod::Pop,
            Self::Map => JsMethod::Map,
            Self::Filter => JsMethod::Filter,
            Self::Find => JsMethod::Find,
            Self::ForEach => JsMethod::ForEach,
            Self::Any => JsMethod::Some,
            Self::All => JsMethod::Every,
            Self::Reverse => JsMethod::Reverse,
            Self::Sort => JsMethod::Sort,
            Self::Join => JsMethod::Join,
            Self::Concat => JsMethod::Concat,
            Self::Flatten => JsMethod::Flat,
            Self::Skip => JsMethod::Slice,
            Self::Get => JsMethod::Get,
            Self::Remove => JsMethod::Delete,
            Self::Clear => JsMethod::Clear,
        }
    }

    pub fn takes_args(&self) -> bool {
        !matches!(
            self,
            Self::Trim | Self::Pop | Self::Reverse | Self::Flatten | Self::Clear
        )
    }

    /// Returns true if this method returns undefined but should return null for Option<T>
    pub fn needs_null_coalesce(&self) -> bool {
        matches!(self, Self::Find | Self::Get | Self::Pop)
    }
}

/// Math methods that call Math.* static functions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathMethod {
    Sqrt,
    Abs,
    Floor,
    Ceil,
    Round,
    Sin,
    Cos,
    Tan,
    Ln,
    Log10,
    Exp,
}

impl MathMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "sqrt" => Some(Self::Sqrt),
            "abs" => Some(Self::Abs),
            "floor" => Some(Self::Floor),
            "ceil" => Some(Self::Ceil),
            "round" => Some(Self::Round),
            "sin" => Some(Self::Sin),
            "cos" => Some(Self::Cos),
            "tan" => Some(Self::Tan),
            "ln" => Some(Self::Ln),
            "log10" => Some(Self::Log10),
            "exp" => Some(Self::Exp),
            _ => None,
        }
    }

    pub fn js_name(&self) -> &'static str {
        match self {
            Self::Sqrt => "sqrt",
            Self::Abs => "abs",
            Self::Floor => "floor",
            Self::Ceil => "ceil",
            Self::Round => "round",
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Ln => "log",
            Self::Log10 => "log10",
            Self::Exp => "exp",
        }
    }
}

/// Time/Duration methods with special handling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeMethod {
    DurationSince,
    Elapsed,
    AsSecs,
    AsMicros,
    AsNanos,
}

impl TimeMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "duration_since" => Some(Self::DurationSince),
            "elapsed" => Some(Self::Elapsed),
            "as_secs" => Some(Self::AsSecs),
            "as_micros" => Some(Self::AsMicros),
            "as_nanos" => Some(Self::AsNanos),
            _ => None,
        }
    }
}

/// Methods with custom/complex compilation logic
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomMethod {
    Enumerate,
    Sum,
    Len,
    IsEmpty,
    IsSome,
    IsNone,
    Clone,
    UnwrapOr,
    OkOr,
    Parse,
    MapErr,
    Chars,
    Fold,
    Take,
    Insert,
    Powi,
    // VecDeque methods
    PushFront,
    PushBack,
    PopFront,
    PopBack,
    // Map methods
    ContainsKey,
    // Iterator methods
    Iter,
    IntoIter,
}

impl CustomMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "enumerate" => Some(Self::Enumerate),
            "sum" => Some(Self::Sum),
            "len" => Some(Self::Len),
            "is_empty" => Some(Self::IsEmpty),
            "is_some" => Some(Self::IsSome),
            "is_none" => Some(Self::IsNone),
            "clone" => Some(Self::Clone),
            "unwrap_or" => Some(Self::UnwrapOr),
            "ok_or" => Some(Self::OkOr),
            "parse" => Some(Self::Parse),
            "map_err" => Some(Self::MapErr),
            "chars" => Some(Self::Chars),
            "fold" => Some(Self::Fold),
            "take" => Some(Self::Take),
            "insert" => Some(Self::Insert),
            "powi" | "powf" | "pow" => Some(Self::Powi),
            "push_front" => Some(Self::PushFront),
            "push_back" => Some(Self::PushBack),
            "pop_front" => Some(Self::PopFront),
            "pop_back" => Some(Self::PopBack),
            "contains_key" => Some(Self::ContainsKey),
            "iter" | "iter_mut" => Some(Self::Iter),
            "into_iter" => Some(Self::IntoIter),
            _ => None,
        }
    }
}

/// Helper to wrap an expression with `as const` for literal type preservation
fn as_const(expr: Expr) -> Expr {
    Expr::TsConstAssertion(swc_ecma_ast::TsConstAssertion {
        span: DUMMY_SP,
        expr: Box::new(expr),
    })
}

impl<'a, 'id> TsCodegen<'a, 'id> {
    /// Generate a namespace-style method call: TypeName.methodName(receiver, ...args)
    fn namespace_method_call(
        &self,
        type_name: &str,
        method_name: &str,
        receiver: Expr,
        mut args: Vec<ExprOrSpread>,
    ) -> Expr {
        let ts_method_name = self.escape_reserved_word(&method_name.to_case(Case::Snake));

        // Prepend receiver as first argument (self)
        args.insert(
            0,
            ExprOrSpread {
                spread: None,
                expr: Box::new(receiver),
            },
        );

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    type_name.into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new(ts_method_name.into(), DUMMY_SP)),
            }))),
            args,
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }
    pub(crate) fn compile_method_call(
        &self,
        receiver: &ResolvedExpression<'id>,
        method_name: &str,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        let receiver_expr = self.compile_expr(receiver);
        let compiled_args: Vec<ExprOrSpread> = args
            .iter()
            .map(|arg| ExprOrSpread {
                spread: None,
                expr: Box::new(self.compile_expr(arg)),
            })
            .collect();

        // Check if this is a user-defined method on a struct/enum
        // If so, we need to use the namespace pattern: TypeName.methodName(self, args)
        // First try with the receiver's type if known
        if let Some(type_name) = self.get_user_defined_type_name(&receiver.resolved_type)
            && self.is_user_defined_method(&type_name, method_name)
        {
            return self.namespace_method_call(
                &type_name,
                method_name,
                receiver_expr,
                compiled_args,
            );
        }

        // Fallback: check if there's any user-defined method with this name
        // This handles cases where the receiver type is Unknown but the method exists
        if let Some(owner_type) = self.find_method_owner_type(method_name) {
            return self.namespace_method_call(
                &owner_type,
                method_name,
                receiver_expr,
                compiled_args,
            );
        }

        // Handle Rust-to-TypeScript method mappings using enums

        // 1. Passthrough methods - return receiver unchanged
        if PassthroughMethod::from_str(method_name).is_some() {
            return receiver_expr;
        }

        // 2. Renamed methods - simple name mapping
        if let Some(renamed) = RenamedMethod::from_str(method_name) {
            let args = if renamed.takes_args() {
                compiled_args
            } else {
                vec![]
            };
            let call = self.member_call(receiver_expr, renamed.js_method().as_str(), args);

            // Methods that return undefined but should return null for Option<T>
            if renamed.needs_null_coalesce() {
                return Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::NullishCoalescing,
                    left: Box::new(call),
                    right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))),
                });
            }
            return call;
        }

        // 3. Math methods - call Math.* static functions
        if let Some(math) = MathMethod::from_str(method_name) {
            return self.static_math_call(math.js_name(), receiver_expr);
        }

        // 4. Time methods
        if let Some(time) = TimeMethod::from_str(method_name) {
            return self.compile_time_method(time, receiver_expr, &compiled_args);
        }

        // 5. Custom methods with complex logic
        if let Some(custom) = CustomMethod::from_str(method_name) {
            return self.compile_custom_method(custom, receiver, receiver_expr, compiled_args);
        }

        // Default: convert to camelCase and call
        let ts_method_name = method_name.to_case(Case::Camel);
        self.member_call(receiver_expr, &ts_method_name, compiled_args)
    }

    /// Compile time-related methods
    fn compile_time_method(
        &self,
        method: TimeMethod,
        receiver_expr: Expr,
        compiled_args: &[ExprOrSpread],
    ) -> Expr {
        match method {
            TimeMethod::DurationSince if compiled_args.len() == 1 => {
                // receiver.getTime() - arg.getTime() (returns milliseconds)
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Sub,
                    left: Box::new(self.member_call(
                        receiver_expr,
                        JsMethod::GetTime.as_str(),
                        vec![],
                    )),
                    right: Box::new(self.member_call(
                        *compiled_args[0].expr.clone(),
                        JsMethod::GetTime.as_str(),
                        vec![],
                    )),
                })
            }
            TimeMethod::Elapsed => {
                // Date.now() - receiver
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Sub,
                    left: Box::new(Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(Ident::new(
                                JsGlobal::Date.as_str().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))),
                            prop: MemberProp::Ident(IdentName::new(
                                JsMethod::Now.as_str().into(),
                                DUMMY_SP,
                            )),
                        }))),
                        args: vec![],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
                    })),
                    right: Box::new(receiver_expr),
                })
            }
            TimeMethod::AsSecs => {
                // Math.floor(receiver / 1000)
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            JsGlobal::Math.as_str().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new(
                            JsMethod::Floor.as_str().into(),
                            DUMMY_SP,
                        )),
                    }))),
                    args: vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::Div,
                            left: Box::new(Expr::Paren(ParenExpr {
                                span: DUMMY_SP,
                                expr: Box::new(receiver_expr),
                            })),
                            right: Box::new(Expr::Lit(Lit::Num(Number {
                                span: DUMMY_SP,
                                value: 1000.0,
                                raw: None,
                            }))),
                        })),
                    }],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }
            TimeMethod::AsMicros => {
                // receiver * 1000
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Mul,
                    left: Box::new(receiver_expr),
                    right: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: 1000.0,
                        raw: None,
                    }))),
                })
            }
            TimeMethod::AsNanos => {
                // receiver * 1000000
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Mul,
                    left: Box::new(receiver_expr),
                    right: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: 1_000_000.0,
                        raw: None,
                    }))),
                })
            }
            _ => receiver_expr,
        }
    }

    /// Compile custom methods with complex logic
    fn compile_custom_method(
        &self,
        method: CustomMethod,
        receiver: &ResolvedExpression<'id>,
        receiver_expr: Expr,
        compiled_args: Vec<ExprOrSpread>,
    ) -> Expr {
        match method {
            CustomMethod::Enumerate => {
                // Determine element type T from receiver
                // For Maps (HashMap, BTreeMap), element type is [K, V] tuple
                let map_tuple_type: Option<ResolvedType<'id>> = match &receiver.resolved_type {
                    ResolvedType::Generic(generic)
                        if matches!(generic.base.name.as_str(), "HashMap" | "BTreeMap" | "Map") =>
                    {
                        // Map iteration yields [K, V] tuples
                        let mut params_iter = generic.params.iter();
                        let key_type = params_iter.next().and_then(|p| match p {
                            crate::semantic::GenericParam::Type(t) => Some(t.clone()),
                            _ => None,
                        });
                        let value_type = params_iter.next().and_then(|p| match p {
                            crate::semantic::GenericParam::Type(t) => Some(t.clone()),
                            _ => None,
                        });
                        match (key_type, value_type) {
                            (Some(k), Some(v)) => Some(ResolvedType::Tuple(vec![k, v])),
                            _ => None,
                        }
                    }
                    _ => None,
                };

                let element_type: Option<&ResolvedType<'id>> = if map_tuple_type.is_some() {
                    map_tuple_type.as_ref()
                } else {
                    match &receiver.resolved_type {
                        ResolvedType::Array { element_type, .. }
                        | ResolvedType::Slice(element_type) => Some(element_type.as_ref()),
                        // Handle &[T] references
                        ResolvedType::Reference(r) => match r.element_type.as_ref() {
                            ResolvedType::Array { element_type, .. }
                            | ResolvedType::Slice(element_type) => Some(element_type.as_ref()),
                            _ => None,
                        },
                        ResolvedType::Generic(generic) => {
                            // Assume first param is the element type for Vec, etc.
                            generic.params.first().and_then(|p| match p {
                                crate::semantic::GenericParam::Type(t) => Some(t),
                                _ => None,
                            })
                        }
                        _ => None,
                    }
                };

                // Create arrow function: (v, i) => [i, v] as [number, T]
                let body_expr = if let Some(elem_ty) = element_type {
                    use crate::codegen::typescript::types::TypeCompiler;
                    use swc_ecma_ast::{
                        TsAsExpr, TsKeywordType, TsKeywordTypeKind, TsTupleElement, TsTupleType,
                        TsType,
                    };

                    let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
                    let ts_elem_type = type_compiler.compile(elem_ty);

                    let tuple_type = TsType::TsTupleType(TsTupleType {
                        span: DUMMY_SP,
                        elem_types: vec![
                            TsTupleElement {
                                span: DUMMY_SP,
                                label: None,
                                ty: Box::new(TsType::TsKeywordType(TsKeywordType {
                                    span: DUMMY_SP,
                                    kind: TsKeywordTypeKind::TsNumberKeyword,
                                })),
                            },
                            TsTupleElement {
                                span: DUMMY_SP,
                                label: None,
                                ty: Box::new(ts_elem_type),
                            },
                        ],
                    });

                    Expr::TsAs(TsAsExpr {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Array(ArrayLit {
                            span: DUMMY_SP,
                            elems: vec![
                                Some(ExprOrSpread {
                                    spread: None,
                                    expr: Box::new(Expr::Ident(Ident::new(
                                        InternalVar::TempI.as_str().into(),
                                        DUMMY_SP,
                                        SyntaxContext::empty(),
                                    ))),
                                }),
                                Some(ExprOrSpread {
                                    spread: None,
                                    expr: Box::new(Expr::Ident(Ident::new(
                                        InternalVar::TempV.as_str().into(),
                                        DUMMY_SP,
                                        SyntaxContext::empty(),
                                    ))),
                                }),
                            ],
                        })),
                        type_ann: Box::new(tuple_type),
                    })
                } else {
                    // Fallback: use `as const` to preserve tuple type
                    use swc_ecma_ast::TsConstAssertion;
                    Expr::TsConstAssertion(TsConstAssertion {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Array(ArrayLit {
                            span: DUMMY_SP,
                            elems: vec![
                                Some(ExprOrSpread {
                                    spread: None,
                                    expr: Box::new(Expr::Ident(Ident::new(
                                        InternalVar::TempI.as_str().into(),
                                        DUMMY_SP,
                                        SyntaxContext::empty(),
                                    ))),
                                }),
                                Some(ExprOrSpread {
                                    spread: None,
                                    expr: Box::new(Expr::Ident(Ident::new(
                                        InternalVar::TempV.as_str().into(),
                                        DUMMY_SP,
                                        SyntaxContext::empty(),
                                    ))),
                                }),
                            ],
                        })),
                    })
                };

                let arrow = Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(
                                InternalVar::TempV.as_str().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            type_ann: None,
                        }),
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(
                                InternalVar::TempI.as_str().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            type_ann: None,
                        }),
                    ],
                    body: Box::new(BlockStmtOrExpr::Expr(Box::new(body_expr))),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                });

                // Map and Set don't have .map() - need to convert to array first
                let is_map_or_set = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(g) if matches!(
                        g.base.name.as_str(),
                        "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet"
                    )
                );

                let iterable_expr = if is_map_or_set {
                    // Wrap in Array.from(receiver) for Map/Set
                    Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(Ident::new(
                                "Array".into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))),
                            prop: MemberProp::Ident(IdentName::new("from".into(), DUMMY_SP)),
                        }))),
                        args: vec![ExprOrSpread {
                            spread: None,
                            expr: Box::new(receiver_expr),
                        }],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
                    })
                } else {
                    receiver_expr
                };

                self.member_call(
                    iterable_expr,
                    JsMethod::Map.as_str(),
                    vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(arrow),
                    }],
                )
            }

            CustomMethod::Sum => {
                let reducer = Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(
                                InternalVar::TempA.as_str().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            type_ann: None,
                        }),
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new(
                                InternalVar::TempB.as_str().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            type_ann: None,
                        }),
                    ],
                    body: Box::new(BlockStmtOrExpr::Expr(Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::Add,
                        left: Box::new(Expr::Ident(Ident::new(
                            InternalVar::TempA.as_str().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        right: Box::new(Expr::Ident(Ident::new(
                            InternalVar::TempB.as_str().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                    })))),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                });
                self.member_call(
                    receiver_expr,
                    JsMethod::Reduce.as_str(),
                    vec![
                        ExprOrSpread {
                            spread: None,
                            expr: Box::new(reducer),
                        },
                        ExprOrSpread {
                            spread: None,
                            expr: Box::new(Expr::Lit(Lit::Num(Number {
                                span: DUMMY_SP,
                                value: 0.0,
                                raw: None,
                            }))),
                        },
                    ],
                )
            }

            CustomMethod::Len => {
                // Check receiver type to determine how to get length
                // Shim collections and slices (which are typed as Vec<T>) use .len() method
                let is_shim_collection = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(g) if matches!(
                        g.base.name.as_str(),
                        "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" |
                        "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap"
                    )
                );
                let is_slice_or_array = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Slice(_) | ResolvedType::Array { .. }
                );
                let is_ref_to_slice = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Reference(r) if matches!(r.element_type.as_ref(), ResolvedType::Slice(_) | ResolvedType::Array { .. })
                );

                if is_shim_collection || is_slice_or_array || is_ref_to_slice {
                    // Shim collections use .len() method
                    // Slices/arrays are typed as Vec<T> in output, so also use .len()
                    Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(receiver_expr),
                            prop: MemberProp::Ident(IdentName::new("len".into(), DUMMY_SP)),
                        }))),
                        args: vec![],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
                    })
                } else {
                    // Fallback for unknown types - use .length property
                    Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(receiver_expr),
                        prop: MemberProp::Ident(IdentName::new(
                            JsProperty::Length.as_str().into(),
                            DUMMY_SP,
                        )),
                    })
                }
            }

            CustomMethod::IsSome => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::NotEqEq,
                left: Box::new(receiver_expr),
                right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))),
            }),

            CustomMethod::IsNone => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::EqEqEq,
                left: Box::new(receiver_expr),
                right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))),
            }),

            CustomMethod::IsEmpty => {
                // Check if this is a Vec-like type that has .isEmpty() method
                let is_vec_like = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(g) if matches!(
                        g.base.name.as_str(),
                        "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet"
                    )
                ) || matches!(
                    &receiver.resolved_type,
                    ResolvedType::Slice(_) | ResolvedType::Array { .. }
                );

                if is_vec_like {
                    // Vec shim uses .isEmpty() method
                    Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(receiver_expr),
                            prop: MemberProp::Ident(IdentName::new("isEmpty".into(), DUMMY_SP)),
                        }))),
                        args: vec![],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
                    })
                } else {
                    // Fallback: .length === 0
                    Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::EqEqEq,
                        left: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(receiver_expr),
                            prop: MemberProp::Ident(IdentName::new(
                                JsProperty::Length.as_str().into(),
                                DUMMY_SP,
                            )),
                        })),
                        right: Box::new(Expr::Lit(Lit::Num(Number {
                            span: DUMMY_SP,
                            value: 0.0,
                            raw: None,
                        }))),
                    })
                }
            }

            CustomMethod::Clone => Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                    JsGlobal::StructuredClone.as_str().into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                )))),
                args: vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(receiver_expr),
                }],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),

            CustomMethod::UnwrapOr if compiled_args.len() == 1 => {
                // receiver ?? default
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::NullishCoalescing,
                    left: Box::new(receiver_expr),
                    right: compiled_args[0].expr.clone(),
                })
            }

            CustomMethod::OkOr if compiled_args.len() == 1 => {
                // Option<T>.ok_or(err) -> Result<T, E>
                // receiver !== null ? { ok: true, value: receiver } : { ok: false, error: err }
                let temp_var = Ident::new("__opt".into(), DUMMY_SP, SyntaxContext::empty());

                // Store receiver in temp var to avoid double evaluation
                let var_decl = Stmt::Decl(
                    VarDecl {
                        span: DUMMY_SP,
                        kind: VarDeclKind::Const,
                        declare: false,
                        decls: vec![VarDeclarator {
                            span: DUMMY_SP,
                            name: Pat::Ident(swc_ecma_ast::BindingIdent {
                                id: temp_var.clone(),
                                type_ann: None,
                            }),
                            init: Some(Box::new(receiver_expr)),
                            definite: false,
                        }],
                        ctxt: SyntaxContext::empty(),
                    }
                    .into(),
                );

                // __opt !== null
                let condition = Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::NotEqEq,
                    left: Box::new(Expr::Ident(temp_var.clone())),
                    right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))),
                });

                // { ok: true, value: __opt } as const
                let ok_result = as_const(Expr::Object(ObjectLit {
                    span: DUMMY_SP,
                    props: vec![
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Ok.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                    span: DUMMY_SP,
                                    value: true,
                                }))),
                            },
                        ))),
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Value.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(Expr::Ident(temp_var.clone())),
                            },
                        ))),
                    ],
                }));

                // { ok: false, error: err } as const
                let err_result = as_const(Expr::Object(ObjectLit {
                    span: DUMMY_SP,
                    props: vec![
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Ok.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                    span: DUMMY_SP,
                                    value: false,
                                }))),
                            },
                        ))),
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Error.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: compiled_args[0].expr.clone(),
                            },
                        ))),
                    ],
                }));

                // IIFE: (() => { const __opt = receiver; return __opt !== null ? ok : err; })()
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Arrow(ArrowExpr {
                            span: DUMMY_SP,
                            params: vec![],
                            body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                                span: DUMMY_SP,
                                stmts: vec![
                                    var_decl,
                                    Stmt::Return(ReturnStmt {
                                        span: DUMMY_SP,
                                        arg: Some(Box::new(Expr::Cond(CondExpr {
                                            span: DUMMY_SP,
                                            test: Box::new(condition),
                                            cons: Box::new(ok_result),
                                            alt: Box::new(err_result),
                                        }))),
                                    }),
                                ],
                                ctxt: SyntaxContext::empty(),
                            })),
                            is_async: false,
                            is_generator: false,
                            type_params: None,
                            return_type: None,
                            ctxt: SyntaxContext::empty(),
                        })),
                    }))),
                    args: vec![],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }

            CustomMethod::Parse => {
                // Simulate parsing a number (most common case)
                // const n = Number(receiver);
                // return isNaN(n) ? { ok: false, error: "ParseError" } : { ok: true, value: n };

                let temp_var = Ident::new(
                    InternalVar::TempN.as_str().into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                );

                // const __n = Number(receiver);
                let var_decl = Stmt::Decl(
                    VarDecl {
                        span: DUMMY_SP,
                        kind: VarDeclKind::Const,
                        declare: false,
                        decls: vec![VarDeclarator {
                            span: DUMMY_SP,
                            name: Pat::Ident(swc_ecma_ast::BindingIdent {
                                id: temp_var.clone(),
                                type_ann: None,
                            }),
                            init: Some(Box::new(Expr::Call(CallExpr {
                                span: DUMMY_SP,
                                callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                                    JsGlobal::Number.as_str().into(),
                                    DUMMY_SP,
                                    SyntaxContext::empty(),
                                )))),
                                args: vec![ExprOrSpread {
                                    spread: None,
                                    expr: Box::new(receiver_expr),
                                }],
                                type_args: None,
                                ctxt: SyntaxContext::empty(),
                            }))),
                            definite: false,
                        }],
                        ctxt: SyntaxContext::empty(),
                    }
                    .into(),
                );

                // Check Number.isNaN(__n)
                let check_nan = Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            JsGlobal::Number.as_str().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("isNaN".into(), DUMMY_SP)),
                    }))),
                    args: vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(Expr::Ident(temp_var.clone())),
                    }],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                });

                // Error result: { ok: false, error: ... } as const
                let error_res = as_const(Expr::Object(ObjectLit {
                    span: DUMMY_SP,
                    props: vec![
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Ok.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                    span: DUMMY_SP,
                                    value: false,
                                }))),
                            },
                        ))),
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Error.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(Expr::Object(ObjectLit {
                                    // Mock error object
                                    span: DUMMY_SP,
                                    props: vec![PropOrSpread::Prop(Box::new(
                                        swc_ecma_ast::Prop::KeyValue(swc_ecma_ast::KeyValueProp {
                                            key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                                JsProperty::Tag.as_str().into(),
                                                DUMMY_SP,
                                            )),
                                            value: Box::new(Expr::Lit(Lit::Str(Str {
                                                span: DUMMY_SP,
                                                value: ErrorTag::ParseIntError.as_str().into(),
                                                raw: None,
                                            }))),
                                        }),
                                    ))],
                                })),
                            },
                        ))),
                    ],
                }));

                // Ok result: { ok: true, value: __n } as const
                let ok_res = as_const(Expr::Object(ObjectLit {
                    span: DUMMY_SP,
                    props: vec![
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Ok.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                    span: DUMMY_SP,
                                    value: true,
                                }))),
                            },
                        ))),
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Value.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(Expr::Ident(temp_var.clone())),
                            },
                        ))),
                    ],
                }));

                // IIFE wrapping
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Arrow(ArrowExpr {
                            span: DUMMY_SP,
                            params: vec![],
                            body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                                span: DUMMY_SP,
                                stmts: vec![
                                    var_decl,
                                    Stmt::Return(ReturnStmt {
                                        span: DUMMY_SP,
                                        arg: Some(Box::new(Expr::Cond(CondExpr {
                                            span: DUMMY_SP,
                                            test: Box::new(check_nan),
                                            cons: Box::new(error_res),
                                            alt: Box::new(ok_res),
                                        }))),
                                    }),
                                ],
                                ctxt: SyntaxContext::empty(),
                            })),
                            is_async: false,
                            is_generator: false,
                            type_params: None,
                            return_type: None,
                            ctxt: SyntaxContext::empty(),
                        })),
                    }))),
                    args: vec![],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }

            CustomMethod::MapErr if compiled_args.len() == 1 => {
                let temp_var = Ident::new(
                    InternalVar::TempRes.as_str().into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                );

                let var_decl = Stmt::Decl(
                    VarDecl {
                        span: DUMMY_SP,
                        kind: VarDeclKind::Const,
                        declare: false,
                        decls: vec![VarDeclarator {
                            span: DUMMY_SP,
                            name: Pat::Ident(swc_ecma_ast::BindingIdent {
                                id: temp_var.clone(),
                                type_ann: None,
                            }),
                            init: Some(Box::new(receiver_expr)),
                            definite: false,
                        }],
                        ctxt: SyntaxContext::empty(),
                    }
                    .into(),
                );

                // Wrap arrow functions in parentheses for IIFE: ((_) => ...)(...)
                let callee_expr = match compiled_args[0].expr.as_ref() {
                    Expr::Arrow(_) => Expr::Paren(ParenExpr {
                        span: DUMMY_SP,
                        expr: compiled_args[0].expr.clone(),
                    }),
                    _ => *compiled_args[0].expr.clone(),
                };

                let op_call = Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(callee_expr)),
                    args: vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(temp_var.clone())),
                            prop: MemberProp::Ident(IdentName::new(
                                JsProperty::Error.as_str().into(),
                                DUMMY_SP,
                            )),
                        })),
                    }],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                });

                // Error result construction: { ok: false, error: op(res.error) } as const
                let error_res = as_const(Expr::Object(ObjectLit {
                    span: DUMMY_SP,
                    props: vec![
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Ok.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                    span: DUMMY_SP,
                                    value: false,
                                }))),
                            },
                        ))),
                        PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                            swc_ecma_ast::KeyValueProp {
                                key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                    JsProperty::Error.as_str().into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(op_call),
                            },
                        ))),
                    ],
                }));

                // if (!__res.ok) return { ok: false, error: op(__res.error) }; return __res;
                let if_stmt = Stmt::If(swc_ecma_ast::IfStmt {
                    span: DUMMY_SP,
                    test: Box::new(Expr::Unary(UnaryExpr {
                        span: DUMMY_SP,
                        op: UnaryOp::Bang,
                        arg: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(temp_var.clone())),
                            prop: MemberProp::Ident(IdentName::new(
                                JsProperty::Ok.as_str().into(),
                                DUMMY_SP,
                            )),
                        })),
                    })),
                    cons: Box::new(Stmt::Return(ReturnStmt {
                        span: DUMMY_SP,
                        arg: Some(Box::new(error_res)),
                    })),
                    alt: None,
                });

                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Arrow(ArrowExpr {
                            span: DUMMY_SP,
                            params: vec![],
                            body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                                span: DUMMY_SP,
                                stmts: vec![
                                    var_decl,
                                    if_stmt,
                                    Stmt::Return(ReturnStmt {
                                        span: DUMMY_SP,
                                        arg: Some(Box::new(Expr::Ident(temp_var.clone()))),
                                    }),
                                ],
                                ctxt: SyntaxContext::empty(),
                            })),
                            is_async: false,
                            is_generator: false,
                            type_params: None,
                            return_type: None,
                            ctxt: SyntaxContext::empty(),
                        })),
                    }))),
                    args: vec![],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }

            CustomMethod::Chars => self.member_call(
                receiver_expr,
                JsMethod::Split.as_str(),
                vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "".into(),
                        raw: None,
                    }))),
                }],
            ),

            CustomMethod::Fold if compiled_args.len() == 2 => self.member_call(
                receiver_expr,
                JsMethod::Reduce.as_str(),
                vec![compiled_args[1].clone(), compiled_args[0].clone()],
            ),

            CustomMethod::Take if compiled_args.len() == 1 => {
                // .take(n) -> .slice(0, n) - but wrap in Vec.from() to preserve Vec type
                let slice_call = self.member_call(
                    receiver_expr,
                    JsMethod::Slice.as_str(),
                    vec![
                        ExprOrSpread {
                            spread: None,
                            expr: Box::new(Expr::Lit(Lit::Num(Number {
                                span: DUMMY_SP,
                                value: 0.0,
                                raw: None,
                            }))),
                        },
                        compiled_args[0].clone(),
                    ],
                );
                // Wrap in Vec.from() to maintain Vec<T> return type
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
                        prop: MemberProp::Ident(IdentName::new("from".into(), DUMMY_SP)),
                    }))),
                    args: vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(slice_call),
                    }],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }

            CustomMethod::Insert if compiled_args.len() == 1 => {
                // For Set: set.insert(value) -> set.insert(value) (shim method)
                self.member_call(receiver_expr, "insert", compiled_args)
            }

            CustomMethod::Insert if compiled_args.len() == 2 => {
                // Map: map.insert(key, value) -> map.insert(key, value) (shim method)
                self.member_call(receiver_expr, "insert", compiled_args)
            }

            CustomMethod::Powi if compiled_args.len() == 1 => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Exp,
                left: Box::new(receiver_expr),
                right: compiled_args[0].expr.clone(),
            }),

            CustomMethod::PushFront => {
                // VecDeque: dq.push_front(v) -> dq.pushFront(v) (shim method)
                self.member_call(receiver_expr, "pushFront", compiled_args)
            }

            CustomMethod::PushBack => {
                // VecDeque: dq.push_back(v) -> dq.pushBack(v) (shim method)
                self.member_call(receiver_expr, "pushBack", compiled_args)
            }

            CustomMethod::PopFront => {
                // VecDeque: dq.pop_front() -> dq.popFront() ?? null (shim method)
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::NullishCoalescing,
                    left: Box::new(self.member_call(receiver_expr, "popFront", vec![])),
                    right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))),
                })
            }

            CustomMethod::PopBack => {
                // VecDeque: dq.pop_back() -> dq.popBack() ?? null (shim method)
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::NullishCoalescing,
                    left: Box::new(self.member_call(receiver_expr, "popBack", vec![])),
                    right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))),
                })
            }

            CustomMethod::ContainsKey => {
                // Map: map.contains_key(k) -> map.containsKey(k) (shim method)
                self.member_call(receiver_expr, "containsKey", compiled_args)
            }

            CustomMethod::Iter | CustomMethod::IntoIter => {
                // For shim collection types (Vec, VecDeque, etc.), call .asSlice() to get
                // the underlying array so iterator methods like .find(), .map() work
                let is_shim_collection = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(g) if matches!(
                        g.base.name.as_str(),
                        "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap"
                    )
                );

                if is_shim_collection {
                    // vec.iter() -> vec.asSlice()
                    self.member_call(receiver_expr, "asSlice", vec![])
                } else {
                    // For slices/arrays (plain JS arrays) and other types, pass through unchanged
                    // JS arrays already have .find(), .map(), etc.
                    receiver_expr
                }
            }

            // Fallback for unmatched custom methods
            _ => receiver_expr,
        }
    }
}
