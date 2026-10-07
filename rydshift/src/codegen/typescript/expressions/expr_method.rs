use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::shared::{
    CustomMethod, ErrorTag, InternalVar, JsGlobal, JsMethod, JsProperty, MathMethod,
    PassthroughMethod, RenamedMethod, ShimType, TimeMethod,
};
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{GenericParam, ResolvedType};
use crate::semantic::ResolvedExpression;
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, CloneIn, GetAllocator, IntoIn};
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, ArrowFunctionBody, BinaryOperator, BindingPattern,
    Expression, FormalParameter, FormalParameterKind, FormalParameters, Ident, IdentifierName,
    LogicalOperator, ObjectPropertyKind, PropertyKey, PropertyKind, Statement, TSTupleElement,
    TSType, TSTypeName, UnaryOperator, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    fn identifier(&self, name: &str) -> Expression<'a> {
        Expression::new_identifier(SPAN, Ident::from_str_in(name, self), self)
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

    fn call(
        &self,
        callee: Expression<'a>,
        arguments: impl IntoIn<'a, ArenaVec<'a, Argument<'a>>>,
    ) -> Expression<'a> {
        Expression::new_call_expression(SPAN, callee, None, arguments, false, self)
    }

    fn static_call(
        &self,
        object: &str,
        method: &str,
        arguments: impl IntoIn<'a, ArenaVec<'a, Argument<'a>>>,
    ) -> Expression<'a> {
        self.call(self.member(self.identifier(object), method), arguments)
    }

    fn plain_parameter(&self, name: &str) -> FormalParameter<'a> {
        FormalParameter::new(
            SPAN,
            [],
            BindingPattern::new_binding_identifier(SPAN, Ident::from_str_in(name, self), self),
            None,
            None,
            false,
            None,
            false,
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
        self.call(arrow, [])
    }

    fn const_declaration(&self, name: &str, initializer: Expression<'a>) -> Statement<'a> {
        Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, Ident::from_str_in(name, self), self),
                None,
                Some(initializer),
                false,
                self,
            )],
            false,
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

    /// Wrap an expression with `as const` for literal type preservation.
    pub(crate) fn as_const(&self, expression: Expression<'a>) -> Expression<'a> {
        Expression::new_ts_as_expression(
            SPAN,
            expression,
            TSType::new_ts_type_reference(
                SPAN,
                TSTypeName::new_identifier_reference(SPAN, "const", self),
                None,
                self,
            ),
            self,
        )
    }

    /// Generate a namespace-style method call: TypeName.methodName(receiver, ...args).
    pub(crate) fn namespace_method_call(
        &self,
        type_name: &str,
        method_name: &str,
        receiver: Expression<'a>,
        mut args: ArenaVec<'a, Argument<'a>>,
    ) -> Expression<'a> {
        let ts_method_name = self.escape_reserved_word(&method_name.to_case(Case::Snake));
        args.insert(0, Argument::from(receiver));
        self.call(
            self.member(self.identifier(type_name), &ts_method_name),
            args,
        )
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
            let call_args = if renamed.takes_args() {
                compiled_args
            } else {
                ArenaVec::new_in(self)
            };
            let call = self.member_call(receiver_expr, renamed.js_method().as_str(), call_args);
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
        compiled_args: &[Argument<'a>],
    ) -> Expression<'a> {
        match method {
            TimeMethod::DurationSince if compiled_args.len() == 1 => {
                let Some(argument) = compiled_args
                    .first()
                    .and_then(Argument::as_expression)
                    .map(|expression| expression.clone_in(self.allocator()))
                else {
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
                self.static_call(JsGlobal::Date.as_str(), JsMethod::Now.as_str(), []),
                BinaryOperator::Subtraction,
                receiver_expr,
                self,
            ),
            TimeMethod::AsSecs => self.static_call(
                JsGlobal::Math.as_str(),
                JsMethod::Floor.as_str(),
                [Argument::from(Expression::new_binary_expression(
                    SPAN,
                    receiver_expr,
                    BinaryOperator::Division,
                    self.number_literal(1000.0),
                    self,
                ))],
            ),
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
                let map_tuple_type = match &receiver.resolved_type {
                    ResolvedType::Generic(generic)
                        if matches!(generic.base.name.as_str(), "HashMap" | "BTreeMap" | "Map") =>
                    {
                        let mut parameters = generic.params.iter();
                        let key_type = parameters.next().and_then(|parameter| match parameter {
                            GenericParam::Type(ty) => Some(ty.clone()),
                            _ => None,
                        });
                        let value_type = parameters.next().and_then(|parameter| match parameter {
                            GenericParam::Type(ty) => Some(ty.clone()),
                            _ => None,
                        });
                        match (key_type, value_type) {
                            (Some(key), Some(value)) => Some(ResolvedType::Tuple(vec![key, value])),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                let element_type = if map_tuple_type.is_some() {
                    map_tuple_type.as_ref()
                } else {
                    match &receiver.resolved_type {
                        ResolvedType::Array { element_type, .. }
                        | ResolvedType::Slice(element_type) => Some(element_type.as_ref()),
                        ResolvedType::Reference(reference) => match reference.element_type.as_ref()
                        {
                            ResolvedType::Array { element_type, .. }
                            | ResolvedType::Slice(element_type) => Some(element_type.as_ref()),
                            _ => None,
                        },
                        ResolvedType::Generic(generic) => {
                            generic
                                .params
                                .first()
                                .and_then(|parameter| match parameter {
                                    GenericParam::Type(ty) => Some(ty),
                                    _ => None,
                                })
                        }
                        _ => None,
                    }
                };
                let tuple_value = Expression::new_array_expression(
                    SPAN,
                    [
                        ArrayExpressionElement::new_identifier(
                            SPAN,
                            InternalVar::TempI.as_str(),
                            self,
                        ),
                        ArrayExpressionElement::new_identifier(
                            SPAN,
                            InternalVar::TempV.as_str(),
                            self,
                        ),
                    ],
                    self,
                );
                let body = if let Some(element_type) = element_type {
                    let type_compiler =
                        TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
                    Expression::new_ts_as_expression(
                        SPAN,
                        tuple_value,
                        TSType::new_ts_tuple_type(
                            SPAN,
                            [
                                TSTupleElement::new_ts_number_keyword(SPAN, self),
                                TSTupleElement::from(type_compiler.compile(element_type)),
                            ],
                            self,
                        ),
                        self,
                    )
                } else {
                    self.as_const(tuple_value)
                };
                let arrow = self.make_arrow_fn(
                    ArenaVec::from_array_in(
                        [
                            self.plain_parameter(InternalVar::TempV.as_str()),
                            self.plain_parameter(InternalVar::TempI.as_str()),
                        ],
                        self,
                    ),
                    body,
                );
                let is_map_or_set = matches!(
                    &receiver.resolved_type,
                    ResolvedType::Generic(generic) if matches!(
                        generic.base.name.as_str(),
                        "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet"
                    )
                );
                let iterable = if is_map_or_set {
                    self.static_call("Array", "from", [Argument::from(receiver_expr)])
                } else {
                    receiver_expr
                };
                self.member_call(
                    iterable,
                    JsMethod::Map.as_str(),
                    ArenaVec::from_array_in([Argument::from(arrow)], self),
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
                let reducer = self.make_arrow_fn(
                    ArenaVec::from_array_in(
                        [
                            self.plain_parameter(InternalVar::TempA.as_str()),
                            self.plain_parameter(InternalVar::TempB.as_str()),
                        ],
                        self,
                    ),
                    reducer_body,
                );
                self.member_call(
                    receiver_expr,
                    JsMethod::Reduce.as_str(),
                    ArenaVec::from_array_in(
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
                        "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" | "HashMap"
                            | "BTreeMap" | "HashSet" | "BTreeSet"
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
            CustomMethod::Clone => self.call(
                self.identifier(JsGlobal::StructuredClone.as_str()),
                [Argument::from(receiver_expr)],
            ),
            CustomMethod::UnwrapOr if compiled_args.len() == 1 => {
                let Some(default_value) = compiled_args
                    .first()
                    .and_then(Argument::as_expression)
                    .map(|expression| expression.clone_in(self.allocator()))
                else {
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
                let Some(error) = compiled_args
                    .first()
                    .and_then(Argument::as_expression)
                    .map(|expression| expression.clone_in(self.allocator()))
                else {
                    return receiver_expr;
                };
                let temp_name = "__opt";
                let condition = Expression::new_binary_expression(
                    SPAN,
                    self.identifier(temp_name),
                    BinaryOperator::StrictInequality,
                    Expression::new_null_literal(SPAN, self),
                    self,
                );
                let ok_result = self.make_ok_result(self.identifier(temp_name));
                let error_result = self.make_error_result(error);
                self.iife(ArenaVec::from_array_in(
                    [
                        self.const_declaration(temp_name, receiver_expr),
                        Statement::new_return_statement(
                            SPAN,
                            Some(Expression::new_conditional_expression(
                                SPAN,
                                condition,
                                ok_result,
                                error_result,
                                self,
                            )),
                            self,
                        ),
                    ],
                    self,
                ))
            }
            CustomMethod::Parse => {
                let temp_name = InternalVar::TempN.as_str();
                let parsed = self.call(
                    self.identifier(JsGlobal::Number.as_str()),
                    [Argument::from(receiver_expr)],
                );
                let check_nan = self.static_call(
                    JsGlobal::Number.as_str(),
                    "isNaN",
                    [Argument::from(self.identifier(temp_name))],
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
                let error_result = self.make_error_result(parse_error);
                let ok_result = self.make_ok_result(self.identifier(temp_name));
                self.iife(ArenaVec::from_array_in(
                    [
                        self.const_declaration(temp_name, parsed),
                        Statement::new_return_statement(
                            SPAN,
                            Some(Expression::new_conditional_expression(
                                SPAN,
                                check_nan,
                                error_result,
                                ok_result,
                                self,
                            )),
                            self,
                        ),
                    ],
                    self,
                ))
            }
            CustomMethod::MapErr if compiled_args.len() == 1 => {
                let Some(operation) = compiled_args
                    .first()
                    .and_then(Argument::as_expression)
                    .map(|expression| expression.clone_in(self.allocator()))
                else {
                    return receiver_expr;
                };
                let temp_name = InternalVar::TempRes.as_str();
                let operation_call = self.call(
                    operation,
                    [Argument::from(self.member(
                        self.identifier(temp_name),
                        JsProperty::Error.as_str(),
                    ))],
                );
                let error_result = self.make_error_result(operation_call);
                let condition = Expression::new_unary_expression(
                    SPAN,
                    UnaryOperator::LogicalNot,
                    self.member(self.identifier(temp_name), JsProperty::Ok.as_str()),
                    self,
                );
                self.iife(ArenaVec::from_array_in(
                    [
                        self.const_declaration(temp_name, receiver_expr),
                        Statement::new_if_statement(
                            SPAN,
                            condition,
                            Statement::new_return_statement(SPAN, Some(error_result), self),
                            None,
                            self,
                        ),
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
                ArenaVec::from_array_in(
                    [Argument::from(Expression::new_string_literal(
                        SPAN, "", None, self,
                    ))],
                    self,
                ),
            ),
            CustomMethod::Fold if compiled_args.len() == 2 => {
                let mut arguments = compiled_args.iter();
                let (Some(initial), Some(reducer)) = (arguments.next(), arguments.next()) else {
                    return receiver_expr;
                };
                self.member_call(
                    receiver_expr,
                    JsMethod::Reduce.as_str(),
                    ArenaVec::from_array_in(
                        [
                            reducer.clone_in(self.allocator()),
                            initial.clone_in(self.allocator()),
                        ],
                        self,
                    ),
                )
            }
            CustomMethod::Take if compiled_args.len() == 1 => {
                let Some(limit) = compiled_args.first() else {
                    return receiver_expr;
                };
                let slice_call = self.member_call(
                    receiver_expr,
                    JsMethod::Slice.as_str(),
                    ArenaVec::from_array_in(
                        [
                            Argument::from(self.number_literal(0.0)),
                            limit.clone_in(self.allocator()),
                        ],
                        self,
                    ),
                );
                self.shim_tracker().mark_used(ShimType::Vec);
                self.static_call("Vec", "from", [Argument::from(slice_call)])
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
                let Some(exponent) = compiled_args
                    .first()
                    .and_then(Argument::as_expression)
                    .map(|expression| expression.clone_in(self.allocator()))
                else {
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
            CustomMethod::Cmp | CustomMethod::PartialCmp => {
                self.shim_tracker().mark_used(ShimType::Ordering);
                let is_primitive = matches!(&receiver.resolved_type, ResolvedType::Primitive(_));
                if is_primitive && compiled_args.len() == 1 {
                    let Some(other) = compiled_args
                        .first()
                        .and_then(Argument::as_expression)
                        .map(|expression| expression.clone_in(self.allocator()))
                    else {
                        return receiver_expr;
                    };
                    self.static_call(
                        JsGlobal::Math.as_str(),
                        "sign",
                        [Argument::from(Expression::new_binary_expression(
                            SPAN,
                            receiver_expr,
                            BinaryOperator::Subtraction,
                            other,
                            self,
                        ))],
                    )
                } else {
                    let method_name = if matches!(method, CustomMethod::Cmp) {
                        "cmp"
                    } else {
                        "partialCmp"
                    };
                    self.member_call(receiver_expr, method_name, compiled_args)
                }
            }
            _ => receiver_expr,
        }
    }
}
