//! # Semantic Analyzer: Expression Analysis

// Include all the expression-specific analyzer modules
mod binary;
mod call;
mod unary;
mod expr_if;
mod expr_struct;
mod expr_tuple;
mod expr_array;
mod expr_field;
mod expr_index;
mod expr_loop;
mod expr_while;
mod expr_for;
mod expr_closure;
mod expr_reference;
mod expr_cast;
mod expr_return;
mod expr_break;
mod expr_continue;
mod expr_macro;

use crate::semantic::{
    ResolvedAssignOp, ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral,
    ResolvedType, SemanticAnalyzer, PrimitiveType, SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(super) fn analyze_expr(&mut self, expr: &syn::Expr) -> ResolvedExpression<'id> {
        let (kind, resolved_type) = match expr {
            syn::Expr::Path(e) => self.analyze_expr_path(e),
            syn::Expr::Lit(e) => self.analyze_expr_lit(&e.lit),
            syn::Expr::Block(e) => self.analyze_expr_block(e),
            syn::Expr::Match(e) => self.analyze_expr_match(e),
            syn::Expr::Call(e) => self.analyze_expr_call(e),
            syn::Expr::MethodCall(e) => self.analyze_expr_method_call(e),
            syn::Expr::Binary(e) => self.analyze_expr_binary(e),
            syn::Expr::Unary(e) => self.analyze_expr_unary(e),
            syn::Expr::If(e) => self.analyze_expr_if(e),
            syn::Expr::Struct(e) => self.analyze_expr_struct(e),
            syn::Expr::Tuple(e) => self.analyze_expr_tuple(e),
            syn::Expr::Array(e) => self.analyze_expr_array(e),
            syn::Expr::Field(e) => self.analyze_expr_field(e),
            syn::Expr::Index(e) => self.analyze_expr_index(e),
            syn::Expr::Loop(e) => self.analyze_expr_loop(e),
            syn::Expr::While(e) => self.analyze_expr_while(e),
            syn::Expr::ForLoop(e) => self.analyze_expr_for(e),
            syn::Expr::Closure(e) => self.analyze_expr_closure(e),
            syn::Expr::Reference(e) => self.analyze_expr_reference(e),
            syn::Expr::Paren(e) => return self.analyze_expr(&e.expr),
            syn::Expr::Cast(e) => self.analyze_expr_cast(e),
            syn::Expr::Return(e) => self.analyze_expr_return(e),
            syn::Expr::Break(e) => self.analyze_expr_break(e),
            syn::Expr::Continue(e) => self.analyze_expr_continue(e),
            syn::Expr::Assign(e) => self.analyze_expr_assign(e),
            syn::Expr::Range(e) => self.analyze_expr_range(e),
            syn::Expr::Let(e) => self.analyze_expr_let(e),
            syn::Expr::Macro(e) => self.analyze_expr_macro(e),
            _ => (
                ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
                ResolvedType::Unit,
            ),
        };
        ResolvedExpression {
            kind,
            resolved_type,
        }
    }

    // --- Core Expression Analyzers ---

    pub(super) fn analyze_expr_path(
        &mut self,
        expr: &syn::ExprPath,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        use crate::semantic::{GenericParam, GenericType, NamedType, SymbolId};

        // Get the path segments
        let path = &expr.path;

        // Simple case: single-segment path (variable or function name)
        if path.segments.len() == 1 {
            let name = path.segments[0].ident.to_string();

            // Handle `None` as a special prelude enum variant
            if name == "None" {
                let option_type = ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: "Option".to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![GenericParam::Type(ResolvedType::Unknown)],
                });
                return (
                    ResolvedExpressionKind::PreludeEnumVariant {
                        enum_name: "Option".to_string(),
                        variant_name: "None".to_string(),
                        args: vec![],
                    },
                    option_type,
                );
            }

            // Try to resolve as a variable in scope
            if let Some(id) = self.current_scope.resolve(&name, &self.generic_context_stack)
                && let Some(info) = self.module.symbol_table.get(id) {
                    let ty = match info {
                        SymbolInfo::Variable { ty, .. } => ty.clone(),
                        SymbolInfo::Function { signature, .. } => {
                            ResolvedType::Function(signature.clone())
                        }
                        SymbolInfo::GenericParam { .. } => ResolvedType::Unknown,
                        _ => ResolvedType::Unknown,
                    };
                    return (ResolvedExpressionKind::Variable(id), ty);
                }
        }

        // Multi-segment path: could be an enum variant like Message::Quit
        // or a static method call like Calculator::new
        if path.segments.len() == 2 {
            let type_name = path.segments[0].ident.to_string();
            let method_name = path.segments[1].ident.to_string();

            // Handle Self::method() calls
            let resolved_type_name = if type_name == "Self" {
                // Get the current self type from the impl context
                self.current_self_type_name.clone()
            } else {
                Some(type_name.clone())
            };

            // Try to resolve as an enum variant
            if let Some(type_id) = self.current_scope.resolve(&type_name, &self.generic_context_stack)
                && let Some(SymbolInfo::Enum { .. }) = self.module.symbol_table.get(type_id) {
                    // For enum variants, we return the enum type
                    let ty = ResolvedType::Named(crate::semantic::NamedType {
                        name: type_name,
                        id: type_id,
                        token: self.module.id,
                    });
                    return (
                        ResolvedExpressionKind::Variable(type_id),
                        ty,
                    );
                }

            // Try to resolve as a static/associated method call like Calculator::new
            if let Some(actual_type_name) = resolved_type_name {
                // Methods are registered with qualified names like "Calculator::new"
                let qualified_name = format!("{}::{}", actual_type_name, method_name);
                if let Some(id) = self.current_scope.resolve(&qualified_name, &self.generic_context_stack)
                    && let Some(info) = self.module.symbol_table.get(id)
                        && let SymbolInfo::Function { signature, .. } = info {
                            return (
                                ResolvedExpressionKind::Variable(id),
                                ResolvedType::Function(signature.clone()),
                            );
                        }
            }

            // Handle stdlib constants like SystemTime::UNIX_EPOCH
            if let Some((kind, ty)) = self.try_std_constant(&type_name, &method_name) {
                return (kind, ty);
            }
        }

        // Fallback: couldn't resolve the path
        (ResolvedExpressionKind::Literal(ResolvedLiteral::Unit), ResolvedType::Unknown)
    }

    pub(super) fn analyze_expr_lit(
        &mut self,
        lit: &syn::Lit,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let (resolved_lit, resolved_type) = match lit {
            syn::Lit::Str(s) => (
                ResolvedLiteral::String(s.value()),
                ResolvedType::Primitive(PrimitiveType::String),
            ),
            syn::Lit::Int(i) => {
                let suffix = i.suffix();
                let ty = if suffix.contains("64") || suffix.contains("128") {
                    PrimitiveType::BigInt
                } else {
                    PrimitiveType::Number
                };
                (ResolvedLiteral::Number(i.base10_digits().to_string()), ResolvedType::Primitive(ty))
            }
            syn::Lit::Float(f) => (
                ResolvedLiteral::Number(f.base10_digits().to_string()),
                ResolvedType::Primitive(PrimitiveType::Number),
            ),
            syn::Lit::Bool(b) => (
                ResolvedLiteral::Bool(b.value()),
                ResolvedType::Primitive(PrimitiveType::Bool),
            ),
            syn::Lit::Char(c) => (
                ResolvedLiteral::Char(c.value()),
                ResolvedType::Primitive(PrimitiveType::Char),
            ),
            _ => (ResolvedLiteral::Unit, ResolvedType::Unit),
        };
        (ResolvedExpressionKind::Literal(resolved_lit), resolved_type)
    }

    /// Try to handle stdlib constants like SystemTime::UNIX_EPOCH, std::f64::consts::PI, etc.
    fn try_std_constant(
        &self,
        type_name: &str,
        const_name: &str,
    ) -> Option<(ResolvedExpressionKind<'id>, ResolvedType<'id>)> {
        match (type_name, const_name) {
            // SystemTime::UNIX_EPOCH
            ("SystemTime", "UNIX_EPOCH") => Some((
                ResolvedExpressionKind::StdTypeConstructor {
                    type_name: "SystemTime".to_string(),
                    method_name: "UNIX_EPOCH".to_string(),
                    args: vec![],
                },
                ResolvedType::Unknown,
            )),
            // f64::consts or similar - these are typically accessed through std::f64::consts::PI
            // But for now, we'll just handle common math constants
            ("f64" | "f32", "PI" | "E" | "TAU" | "SQRT_2" | "LN_2" | "LN_10") => {
                let value = match const_name {
                    "PI" => "Math.PI",
                    "E" => "Math.E",
                    "TAU" => "(2 * Math.PI)",
                    "SQRT_2" => "Math.SQRT2",
                    "LN_2" => "Math.LN2",
                    "LN_10" => "Math.LN10",
                    _ => return None,
                };
                Some((
                    ResolvedExpressionKind::Literal(ResolvedLiteral::String(value.to_string())),
                    ResolvedType::Primitive(PrimitiveType::Number),
                ))
            }
            _ => None,
        }
    }

    pub(super) fn analyze_expr_block(
        &mut self,
        expr: &syn::ExprBlock,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let block = self.analyze_block(&expr.block);
        let ty = block.tail_expression
            .as_ref()
            .map(|e| e.resolved_type.clone())
            .unwrap_or(ResolvedType::Unit);
        (ResolvedExpressionKind::Block(block), ty)
    }

    pub(super) fn analyze_expr_match(
        &mut self,
        expr: &syn::ExprMatch,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let scrutinee = self.analyze_expr(&expr.expr);

        let mut arms = Vec::new();
        let mut result_type = ResolvedType::Unknown;

        for arm in &expr.arms {
            let pattern = self.analyze_pattern(&arm.pat);
            let guard = arm.guard.as_ref().map(|(_, g)| Box::new(self.analyze_expr(g)));
            let body = Box::new(self.analyze_expr(&arm.body));

            // Use the first arm's type as the result type
            if result_type == ResolvedType::Unknown {
                result_type = body.resolved_type.clone();
            }

            arms.push(crate::semantic::ResolvedMatchArm {
                pattern,
                guard,
                body,
            });
        }

        (
            ResolvedExpressionKind::Match {
                expression: Box::new(scrutinee),
                arms,
            },
            result_type,
        )
    }

    pub(super) fn analyze_expr_method_call(
        &mut self,
        expr: &syn::ExprMethodCall,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let receiver = Box::new(self.analyze_expr(&expr.receiver));
        let method_name = expr.method.to_string();
        let args: Vec<ResolvedExpression<'id>> = expr.args.iter()
            .map(|arg| self.analyze_expr(arg))
            .collect();

        // Resolve type arguments if present
        let type_args = if let Some(turbofish) = &expr.turbofish {
            turbofish.args.iter()
                .filter_map(|arg| match arg {
                    syn::GenericArgument::Type(ty) => Some(self.resolve_type(ty)),
                    _ => None,
                })
                .collect()
        } else {
            Vec::new()
        };

        // Try to determine return type from receiver type and method name
        let return_type = self.resolve_method_return_type(&receiver.resolved_type, &method_name);

        (
            ResolvedExpressionKind::MethodCall {
                receiver,
                method_name,
                args,
                type_args,
            },
            return_type,
        )
    }

    fn resolve_method_return_type(&self, receiver_type: &ResolvedType<'id>, method_name: &str) -> ResolvedType<'id> {
        // Handle common method patterns
        match method_name {
            "to_string" | "clone" => receiver_type.clone(),
            "len" => ResolvedType::Primitive(PrimitiveType::Number),
            "is_empty" | "contains" | "starts_with" | "ends_with" => {
                ResolvedType::Primitive(PrimitiveType::Bool)
            }
            "push" | "pop" | "clear" | "insert" | "remove" => ResolvedType::Unit,
            "iter" | "into_iter" | "iter_mut" => receiver_type.clone(),
            "map" | "filter" | "filter_map" => receiver_type.clone(),
            "collect" => ResolvedType::Unknown, // Would need turbofish to determine
            "unwrap" | "unwrap_or" | "expect" => {
                // For Option<T>, return T
                if let ResolvedType::Generic(g) = receiver_type
                    && g.base.name == "Option"
                        && let Some(crate::semantic::GenericParam::Type(inner)) = g.params.first() {
                            return inner.clone();
                        }
                ResolvedType::Unknown
            }
            _ => ResolvedType::Unknown,
        }
    }

    fn analyze_expr_assign(
        &mut self,
        expr: &syn::ExprAssign,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let target = self.analyze_expr(&expr.left);
        let value = self.analyze_expr(&expr.right);

        // Assignment is a statement-level expression returning unit
        (
            ResolvedExpressionKind::Assign {
                target: Box::new(target),
                op: ResolvedAssignOp::Assign,
                value: Box::new(value),
            },
            ResolvedType::Unit,
        )
    }

    fn analyze_expr_range(
        &mut self,
        expr: &syn::ExprRange,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // For now, treat ranges as Unknown type - they're typically used in iterators
        let _start = expr.start.as_ref().map(|e| self.analyze_expr(e));
        let _end = expr.end.as_ref().map(|e| self.analyze_expr(e));
        (ResolvedExpressionKind::Literal(ResolvedLiteral::Unit), ResolvedType::Unknown)
    }

    fn analyze_expr_let(
        &mut self,
        expr: &syn::ExprLet,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // `if let Some(x) = value` patterns
        // The expression being matched
        let scrutinee = self.analyze_expr(&expr.expr);

        // Analyze the pattern to extract bindings
        let _pattern = self.analyze_pattern(&expr.pat);

        // For `if let`, the result is a boolean (whether the pattern matches)
        // For Option types, this becomes `value !== null`
        // For now, we generate a comparison against null
        let kind = ResolvedExpressionKind::BinaryOp {
            op: crate::semantic::ResolvedBinaryOp::Ne,
            left: Box::new(scrutinee),
            right: Box::new(ResolvedExpression {
                kind: ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
                resolved_type: ResolvedType::Unit,
            }),
        };

        (kind, ResolvedType::Primitive(PrimitiveType::Bool))
    }

    // --- Helper Methods ---

    /// Gets the inner type of a reference type (dereference)
    pub(crate) fn get_dereferenced_type(&self, ty: &ResolvedType<'id>) -> Option<ResolvedType<'id>> {
        match ty {
            ResolvedType::Reference(ref_type) => Some((*ref_type.element_type).clone()),
            ResolvedType::Generic(generic) => {
                // Handle Box<T>, Rc<T>, Arc<T>, etc.
                match generic.base.name.as_str() {
                    "Box" | "Rc" | "Arc" | "RefCell" | "Cell" => {
                        if let Some(crate::semantic::GenericParam::Type(inner)) = generic.params.first() {
                            Some(inner.clone())
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Unifies types from a vector of types (for match arms, loop breaks, etc.)
    pub(crate) fn unify_branch_types_for_vec(&self, types: Vec<ResolvedType<'id>>) -> Option<ResolvedType<'id>> {
        if types.is_empty() {
            return None;
        }

        let mut result = types[0].clone();
        for ty in types.iter().skip(1) {
            result = self.unify_two_types(&result, ty);
        }
        Some(result)
    }

    /// Unifies two types, finding a common type between them
    pub(crate) fn unify_two_types(&self, a: &ResolvedType<'id>, b: &ResolvedType<'id>) -> ResolvedType<'id> {
        if a == b {
            return a.clone();
        }
        if *a == ResolvedType::Never {
            return b.clone();
        }
        if *b == ResolvedType::Never {
            return a.clone();
        }
        if *a == ResolvedType::Unknown || *b == ResolvedType::Unknown {
            return ResolvedType::Unknown;
        }
        // Types are incompatible - return the first
        a.clone()
    }
}
