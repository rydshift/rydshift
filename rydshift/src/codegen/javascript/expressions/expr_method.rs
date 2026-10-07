use super::JsCodegen;
use crate::codegen::Codegen;
use crate::codegen::shared::{
    CustomMethod, ErrorTag, InternalVar, JsGlobal, JsMethod, JsProperty, MathMethod,
    PassthroughMethod, RenamedMethod, ShimType, TimeMethod,
};
use crate::registry::ResolvedType;
use crate::semantic::ResolvedExpression;
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, ArrowFunctionBody, BinaryOperator, BindingPattern,
    Expression, FormalParameter, FormalParameterKind, FormalParameters, Ident, IdentifierName,
    LogicalOperator, ObjectPropertyKind, PropertyKey, PropertyKind, Statement, UnaryOperator,
    VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    /// Generate a namespace-style method call: TypeName.methodName(receiver, ...args)
    fn namespace_method_call(
        &self,
        type_name: &str,
        method_name: &str,
        receiver: Expression<'a>,
        args: ArenaVec<'a, Argument<'a>>,
    ) -> Expression<'a> {
        let method_name = self.escape_reserved_word(&method_name.to_case(Case::Camel));
        let arguments =
            ArenaVec::from_iter_in(std::iter::once(Argument::from(receiver)).chain(args), self);
        let callee = Expression::new_static_member_expression(
            SPAN,
            self.identifier(type_name),
            IdentifierName::new(SPAN, Ident::from_str_in(&method_name, self), self),
            false,
            self,
        );
        Expression::new_call_expression(SPAN, callee, None, arguments, false, self)
    }

    pub(crate) fn compile_method_call(
        &self,
        receiver: &ResolvedExpression,
        method_name: &str,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        let receiver_expr = self.compile_expr(receiver);
        let compiled_args = ArenaVec::from_iter_in(
            args.iter()
                .map(|argument| Argument::from(self.compile_expr(argument))),
            self,
        );

        if let Some(type_name) = Self::get_user_defined_type_name(&receiver.resolved_type)
            && self.is_user_defined_method(&type_name, method_name)
        {
            return self.namespace_method_call(
                &type_name,
                method_name,
                receiver_expr,
                compiled_args,
            );
        }

        if PassthroughMethod::from_str(method_name).is_some() {
            return receiver_expr;
        }

        if let Some(renamed) = RenamedMethod::from_str(method_name) {
            let arguments = if renamed.takes_args() {
                compiled_args
            } else {
                ArenaVec::new_in(self)
            };
            let call = self.member_call(receiver_expr, renamed.js_method().as_str(), arguments);
            if renamed.needs_null_coalesce() {
                return Expression::new_logical_expression(
                    SPAN,
                    call,
                    LogicalOperator::Coalesce,
                    Expression::new_null_literal(SPAN, self),
                    self,
                );
            }
            return call;
        }

        if let Some(math) = MathMethod::from_str(method_name) {
            return self.static_math_call(math.js_name(), receiver_expr);
        }

        if let Some(time) = TimeMethod::from_str(method_name) {
            return self.compile_time_method(time, receiver_expr, &compiled_args);
        }

        if let Some(custom) = CustomMethod::from_str(method_name) {
            return self.compile_custom_method(custom, receiver, receiver_expr, compiled_args);
        }

        self.member_call(
            receiver_expr,
            &method_name.to_case(Case::Camel),
            compiled_args,
        )
    }

    fn compile_time_method(
        &self,
        method: TimeMethod,
        receiver_expr: Expression<'a>,
        compiled_args: &ArenaVec<'a, Argument<'a>>,
    ) -> Expression<'a> {
        match method {
            TimeMethod::DurationSince if compiled_args.len() == 1 => {
                let Some(argument) = self.argument_expression(compiled_args, 0) else {
                    return receiver_expr;
                };
                Expression::new_binary_expression(
                    SPAN,
                    self.member_call(
                        receiver_expr,
                        JsMethod::GetTime.as_str(),
                        ArenaVec::new_in(self),
                    ),
                    BinaryOperator::Subtraction,
                    self.member_call(argument, JsMethod::GetTime.as_str(), ArenaVec::new_in(self)),
                    self,
                )
            }
            TimeMethod::Elapsed => Expression::new_binary_expression(
                SPAN,
                self.static_method_call(
                    JsGlobal::Date.as_str(),
                    JsMethod::Now.as_str(),
                    ArenaVec::new_in(self),
                ),
                BinaryOperator::Subtraction,
                receiver_expr,
                self,
            ),
            TimeMethod::AsSecs => {
                let divided = Expression::new_binary_expression(
                    SPAN,
                    receiver_expr,
                    BinaryOperator::Division,
                    self.number_literal(1000.0),
                    self,
                );
                self.static_method_call(
                    JsGlobal::Math.as_str(),
                    JsMethod::Floor.as_str(),
                    ArenaVec::from_iter_in([Argument::from(divided)], self),
                )
            }
            TimeMethod::AsMicros => Expression::new_binary_expression(
                SPAN,
                receiver_expr,
                BinaryOperator::Multiplication,
                self.number_literal(1000.0),
                self,
            ),
            TimeMethod::AsNanos => Expression::new_binary_expression(
                SPAN,
                receiver_expr,
                BinaryOperator::Multiplication,
                self.number_literal(1_000_000.0),
                self,
            ),
            _ => receiver_expr,
        }
    }

    fn compile_custom_method(
        &self,
        method: CustomMethod,
        receiver: &ResolvedExpression,
        receiver_expr: Expression<'a>,
        compiled_args: ArenaVec<'a, Argument<'a>>,
    ) -> Expression<'a> {
        match method {
            CustomMethod::Enumerate => {
                let arrow = self.expression_arrow(
                    [InternalVar::TempV.as_str(), InternalVar::TempI.as_str()],
                    self.enumerated_pair(),
                );
                let is_map_or_set = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(generic) if matches!(
                        generic.base.name.as_str(),
                        "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet"
                    )
                );
                let iterable = if is_map_or_set {
                    self.static_method_call(
                        "Array",
                        "from",
                        ArenaVec::from_iter_in([Argument::from(receiver_expr)], self),
                    )
                } else {
                    receiver_expr
                };
                self.member_call(
                    iterable,
                    JsMethod::Map.as_str(),
                    ArenaVec::from_iter_in([Argument::from(arrow)], self),
                )
            }
            CustomMethod::Sum => {
                let reducer_body = Expression::new_binary_expression(
                    SPAN,
                    self.identifier(InternalVar::TempA.as_str()),
                    BinaryOperator::Addition,
                    self.identifier(InternalVar::TempB.as_str()),
                    self,
                );
                let reducer = self.expression_arrow(
                    [InternalVar::TempA.as_str(), InternalVar::TempB.as_str()],
                    reducer_body,
                );
                self.member_call(
                    receiver_expr,
                    JsMethod::Reduce.as_str(),
                    ArenaVec::from_iter_in(
                        [
                            Argument::from(reducer),
                            Argument::from(self.number_literal(0.0)),
                        ],
                        self,
                    ),
                )
            }
            CustomMethod::Len => {
                let is_shim_collection = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(generic) if matches!(
                        generic.base.name.as_str(),
                        "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet"
                            | "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap"
                    )
                );
                let is_slice_or_array = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Slice(_) | ResolvedType::Array { .. }
                );
                let is_ref_to_slice = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Reference(reference) if matches!(
                        reference.element_type.as_ref(),
                        ResolvedType::Slice(_) | ResolvedType::Array { .. }
                    )
                );
                if is_shim_collection || is_slice_or_array || is_ref_to_slice {
                    self.member_call(receiver_expr, "len", ArenaVec::new_in(self))
                } else {
                    self.member(receiver_expr, JsProperty::Length.as_str())
                }
            }
            CustomMethod::IsSome => Expression::new_binary_expression(
                SPAN,
                receiver_expr,
                BinaryOperator::StrictInequality,
                Expression::new_null_literal(SPAN, self),
                self,
            ),
            CustomMethod::IsNone => Expression::new_binary_expression(
                SPAN,
                receiver_expr,
                BinaryOperator::StrictEquality,
                Expression::new_null_literal(SPAN, self),
                self,
            ),
            CustomMethod::IsEmpty => {
                let is_vec_like = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(generic) if matches!(
                        generic.base.name.as_str(),
                        "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap"
                            | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet"
                    )
                ) || matches!(
                    &receiver.resolved_type,
                    ResolvedType::Slice(_) | ResolvedType::Array { .. }
                );
                if is_vec_like {
                    self.member_call(receiver_expr, "isEmpty", ArenaVec::new_in(self))
                } else {
                    Expression::new_binary_expression(
                        SPAN,
                        self.member(receiver_expr, JsProperty::Length.as_str()),
                        BinaryOperator::StrictEquality,
                        self.number_literal(0.0),
                        self,
                    )
                }
            }
            CustomMethod::Clone => Expression::new_call_expression(
                SPAN,
                self.identifier(JsGlobal::StructuredClone.as_str()),
                None,
                [Argument::from(receiver_expr)],
                false,
                self,
            ),
            CustomMethod::UnwrapOr if compiled_args.len() == 1 => {
                let Some(default_value) = self.argument_expression(&compiled_args, 0) else {
                    return receiver_expr;
                };
                Expression::new_logical_expression(
                    SPAN,
                    receiver_expr,
                    LogicalOperator::Coalesce,
                    default_value,
                    self,
                )
            }
            CustomMethod::OkOr if compiled_args.len() == 1 => {
                let Some(error) = self.argument_expression(&compiled_args, 0) else {
                    return receiver_expr;
                };
                let temp_name = "__opt";
                let declaration = self.const_statement(temp_name, receiver_expr);
                let condition = Expression::new_binary_expression(
                    SPAN,
                    self.identifier(temp_name),
                    BinaryOperator::StrictInequality,
                    Expression::new_null_literal(SPAN, self),
                    self,
                );
                let result = Expression::new_conditional_expression(
                    SPAN,
                    condition,
                    self.as_const(self.make_ok_result(self.identifier(temp_name))),
                    self.as_const(self.make_error_result(error)),
                    self,
                );
                self.iife(ArenaVec::from_iter_in(
                    [
                        declaration,
                        Statement::new_return_statement(SPAN, Some(result), self),
                    ],
                    self,
                ))
            }
            CustomMethod::Parse => {
                let temp_name = InternalVar::TempN.as_str();
                let parsed = Expression::new_call_expression(
                    SPAN,
                    self.identifier(JsGlobal::Number.as_str()),
                    None,
                    [Argument::from(receiver_expr)],
                    false,
                    self,
                );
                let declaration = self.const_statement(temp_name, parsed);
                let check_nan = self.static_method_call(
                    JsGlobal::Number.as_str(),
                    "isNaN",
                    ArenaVec::from_iter_in([Argument::from(self.identifier(temp_name))], self),
                );
                let parse_error = Expression::new_object_expression(
                    SPAN,
                    [self.object_property(
                        JsProperty::Tag.as_str(),
                        Expression::new_string_literal(
                            SPAN,
                            ErrorTag::ParseIntError.as_str(),
                            None,
                            self,
                        ),
                    )],
                    self,
                );
                let result = Expression::new_conditional_expression(
                    SPAN,
                    check_nan,
                    self.as_const(self.make_error_result(parse_error)),
                    self.as_const(self.make_ok_result(self.identifier(temp_name))),
                    self,
                );
                self.iife(ArenaVec::from_iter_in(
                    [
                        declaration,
                        Statement::new_return_statement(SPAN, Some(result), self),
                    ],
                    self,
                ))
            }
            CustomMethod::MapErr if compiled_args.len() == 1 => {
                let Some(operation) = self.argument_expression(&compiled_args, 0) else {
                    return receiver_expr;
                };
                let temp_name = InternalVar::TempRes.as_str();
                let declaration = self.const_statement(temp_name, receiver_expr);
                let operation_call = Expression::new_call_expression(
                    SPAN,
                    operation,
                    None,
                    [Argument::from(self.member(
                        self.identifier(temp_name),
                        JsProperty::Error.as_str(),
                    ))],
                    false,
                    self,
                );
                let error_result = self.as_const(self.make_error_result(operation_call));
                let condition = Expression::new_unary_expression(
                    SPAN,
                    UnaryOperator::LogicalNot,
                    self.member(self.identifier(temp_name), JsProperty::Ok.as_str()),
                    self,
                );
                let if_statement = Statement::new_if_statement(
                    SPAN,
                    condition,
                    Statement::new_return_statement(SPAN, Some(error_result), self),
                    None,
                    self,
                );
                self.iife(ArenaVec::from_iter_in(
                    [
                        declaration,
                        if_statement,
                        Statement::new_return_statement(
                            SPAN,
                            Some(self.identifier(temp_name)),
                            self,
                        ),
                    ],
                    self,
                ))
            }
            CustomMethod::Chars => self.member_call(
                receiver_expr,
                JsMethod::Split.as_str(),
                ArenaVec::from_iter_in(
                    [Argument::from(Expression::new_string_literal(
                        SPAN, "", None, self,
                    ))],
                    self,
                ),
            ),
            CustomMethod::Fold if compiled_args.len() == 2 => {
                let Some(initial) = compiled_args.first() else {
                    return receiver_expr;
                };
                let Some(operation) = compiled_args.get(1) else {
                    return receiver_expr;
                };
                self.member_call(
                    receiver_expr,
                    JsMethod::Reduce.as_str(),
                    ArenaVec::from_iter_in(
                        [
                            operation.clone_in(self.allocator()),
                            initial.clone_in(self.allocator()),
                        ],
                        self,
                    ),
                )
            }
            CustomMethod::Take if compiled_args.len() == 1 => {
                let Some(count) = compiled_args.first() else {
                    return receiver_expr;
                };
                let slice = self.member_call(
                    receiver_expr,
                    JsMethod::Slice.as_str(),
                    ArenaVec::from_iter_in(
                        [
                            Argument::from(self.number_literal(0.0)),
                            count.clone_in(self.allocator()),
                        ],
                        self,
                    ),
                );
                self.shim_tracker().mark_used(ShimType::Vec);
                self.static_method_call(
                    "Vec",
                    "from",
                    ArenaVec::from_iter_in([Argument::from(slice)], self),
                )
            }
            CustomMethod::Insert if compiled_args.len() == 1 => {
                self.shim_tracker().mark_used(ShimType::HashSet);
                self.member_call(receiver_expr, "insert", compiled_args)
            }
            CustomMethod::Insert if compiled_args.len() == 2 => {
                self.shim_tracker().mark_used(ShimType::HashMap);
                self.member_call(receiver_expr, "insert", compiled_args)
            }
            CustomMethod::Powi if compiled_args.len() == 1 => {
                let Some(exponent) = self.argument_expression(&compiled_args, 0) else {
                    return receiver_expr;
                };
                Expression::new_binary_expression(
                    SPAN,
                    receiver_expr,
                    BinaryOperator::Exponential,
                    exponent,
                    self,
                )
            }
            CustomMethod::PushFront => {
                self.shim_tracker().mark_used(ShimType::VecDeque);
                self.member_call(receiver_expr, "pushFront", compiled_args)
            }
            CustomMethod::PushBack => {
                self.shim_tracker().mark_used(ShimType::VecDeque);
                self.member_call(receiver_expr, "pushBack", compiled_args)
            }
            CustomMethod::PopFront => {
                self.shim_tracker().mark_used(ShimType::VecDeque);
                Expression::new_logical_expression(
                    SPAN,
                    self.member_call(receiver_expr, "popFront", ArenaVec::new_in(self)),
                    LogicalOperator::Coalesce,
                    Expression::new_null_literal(SPAN, self),
                    self,
                )
            }
            CustomMethod::PopBack => {
                self.shim_tracker().mark_used(ShimType::VecDeque);
                Expression::new_logical_expression(
                    SPAN,
                    self.member_call(receiver_expr, "popBack", ArenaVec::new_in(self)),
                    LogicalOperator::Coalesce,
                    Expression::new_null_literal(SPAN, self),
                    self,
                )
            }
            CustomMethod::ContainsKey => {
                self.shim_tracker().mark_used(ShimType::HashMap);
                self.member_call(receiver_expr, "containsKey", compiled_args)
            }
            CustomMethod::Iter | CustomMethod::IntoIter => {
                let is_shim_collection = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(generic) if matches!(
                        generic.base.name.as_str(),
                        "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap"
                    )
                );
                if is_shim_collection {
                    self.member_call(receiver_expr, "asSlice", ArenaVec::new_in(self))
                } else {
                    receiver_expr
                }
            }
            CustomMethod::Contains => {
                let is_set = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(generic) if matches!(
                        generic.base.name.as_str(),
                        "HashSet" | "BTreeSet"
                    )
                );
                if is_set {
                    self.shim_tracker().mark_used(ShimType::HashSet);
                    self.member_call(receiver_expr, "contains", compiled_args)
                } else {
                    self.member_call(receiver_expr, JsMethod::Includes.as_str(), compiled_args)
                }
            }
            CustomMethod::Entry => {
                self.shim_tracker().mark_used(ShimType::Entry);
                self.member_call(receiver_expr, "entry", compiled_args)
            }
            CustomMethod::OrInsert => self.member_call(receiver_expr, "orInsert", compiled_args),
            CustomMethod::OrInsertWith => {
                self.member_call(receiver_expr, "orInsertWith", compiled_args)
            }
            CustomMethod::Cmp => {
                self.shim_tracker().mark_used(ShimType::Ordering);
                let is_primitive = matches!(&receiver.resolved_type, ResolvedType::Primitive(_));
                if is_primitive && compiled_args.len() == 1 {
                    let Some(other) = self.argument_expression(&compiled_args, 0) else {
                        return receiver_expr;
                    };
                    let difference = Expression::new_binary_expression(
                        SPAN,
                        receiver_expr,
                        BinaryOperator::Subtraction,
                        other,
                        self,
                    );
                    self.static_method_call(
                        JsGlobal::Math.as_str(),
                        "sign",
                        ArenaVec::from_iter_in([Argument::from(difference)], self),
                    )
                } else {
                    self.member_call(receiver_expr, "cmp", compiled_args)
                }
            }
            CustomMethod::PartialCmp => {
                self.shim_tracker().mark_used(ShimType::Ordering);
                let is_primitive = matches!(&receiver.resolved_type, ResolvedType::Primitive(_));
                if is_primitive && compiled_args.len() == 1 {
                    let Some(other) = self.argument_expression(&compiled_args, 0) else {
                        return receiver_expr;
                    };
                    let difference = Expression::new_binary_expression(
                        SPAN,
                        receiver_expr,
                        BinaryOperator::Subtraction,
                        other,
                        self,
                    );
                    self.static_method_call(
                        JsGlobal::Math.as_str(),
                        "sign",
                        ArenaVec::from_iter_in([Argument::from(difference)], self),
                    )
                } else {
                    self.member_call(receiver_expr, "partialCmp", compiled_args)
                }
            }
            _ => receiver_expr,
        }
    }

    fn identifier(&self, name: &str) -> Expression<'a> {
        Expression::new_identifier(SPAN, Ident::from_str_in(name, self), self)
    }

    fn as_const(&self, expression: Expression<'a>) -> Expression<'a> {
        expression
    }

    fn member(&self, object: Expression<'a>, property: &str) -> Expression<'a> {
        Expression::new_static_member_expression(
            SPAN,
            object,
            IdentifierName::new(SPAN, Ident::from_str_in(property, self), self),
            false,
            self,
        )
    }

    fn argument_expression(
        &self,
        arguments: &ArenaVec<'a, Argument<'a>>,
        index: usize,
    ) -> Option<Expression<'a>> {
        arguments
            .get(index)
            .and_then(Argument::as_expression)
            .map(|expression| expression.clone_in(self.allocator()))
    }

    fn expression_arrow<const PARAMS: usize>(
        &self,
        names: [&str; PARAMS],
        body: Expression<'a>,
    ) -> Expression<'a> {
        let params = ArenaVec::from_iter_in(
            names.into_iter().map(|name| {
                FormalParameter::new_plain(
                    SPAN,
                    BindingPattern::new_binding_identifier(
                        SPAN,
                        Ident::from_str_in(name, self),
                        self,
                    ),
                    self,
                )
            }),
            self,
        );
        Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::ArrowFormalParameters,
                params,
                None,
                self,
            ),
            None,
            ArrowFunctionBody::from(body),
            self,
        )
    }

    fn enumerated_pair(&self) -> Expression<'a> {
        Expression::new_array_expression(
            SPAN,
            [
                ArrayExpressionElement::from(self.identifier(InternalVar::TempI.as_str())),
                ArrayExpressionElement::from(self.identifier(InternalVar::TempV.as_str())),
            ],
            self,
        )
    }

    fn object_property(&self, name: &str, value: Expression<'a>) -> ObjectPropertyKind<'a> {
        ObjectPropertyKind::new_object_property(
            SPAN,
            PropertyKind::Init,
            PropertyKey::new_static_identifier(SPAN, Ident::from_str_in(name, self), self),
            value,
            false,
            false,
            false,
            self,
        )
    }

    fn const_statement(&self, name: &str, value: Expression<'a>) -> Statement<'a> {
        Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, Ident::from_str_in(name, self), self),
                None,
                Some(value),
                false,
                self,
            )],
            false,
            self,
        )
    }

    fn iife(&self, statements: ArenaVec<'a, Statement<'a>>) -> Expression<'a> {
        let arrow = Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::ArrowFormalParameters,
                [],
                None,
                self,
            ),
            None,
            ArrowFunctionBody::new_function_body(SPAN, [], statements, self),
            self,
        );
        Expression::new_call_expression(SPAN, arrow, None, [], false, self)
    }
}
