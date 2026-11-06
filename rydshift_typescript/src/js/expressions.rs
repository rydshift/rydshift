//! JavaScript expression constructors.

use oxc_ast::ast::{
    Argument, ArrayExpressionElement, ArrowFunctionBody, AssignmentOperator, AssignmentTarget,
    BigintBase, BinaryOperator, Expression, FunctionBody, FunctionType, IdentifierName,
    LogicalOperator, NumberBase, ObjectPropertyKind, PropertyKey, PropertyKind,
    SimpleAssignmentTarget, Statement, TSType, TSTypeAnnotation, TSTypeParameterInstantiation,
    UnaryOperator,
};
use oxc_span::SPAN;

use super::{Function, Js, Param, TypeParam, is_identifier_name};

impl<'a> Js<'a> {
    pub fn ident(&self, name: &str) -> Expression<'a> {
        Expression::new_identifier(SPAN, self.ident_str(name), self)
    }

    pub fn undefined(&self) -> Expression<'a> {
        Expression::new_unary_expression(SPAN, UnaryOperator::Void, self.number(0.0), self)
    }

    pub fn null(&self) -> Expression<'a> {
        Expression::new_null_literal(SPAN, self)
    }

    pub fn bool(&self, value: bool) -> Expression<'a> {
        Expression::new_boolean_literal(SPAN, value, self)
    }

    pub fn number(&self, value: f64) -> Expression<'a> {
        if value.is_sign_negative() && value != 0.0 || value == 0.0 && value.is_sign_negative() {
            let positive =
                Expression::new_numeric_literal(SPAN, -value, None, NumberBase::Decimal, self);
            return Expression::new_unary_expression(
                SPAN,
                UnaryOperator::UnaryNegation,
                positive,
                self,
            );
        }
        if value.is_nan() {
            return self.member(self.ident("Number"), "NaN");
        }
        if value.is_infinite() {
            return self.member(self.ident("Number"), "POSITIVE_INFINITY");
        }
        Expression::new_numeric_literal(SPAN, value, None, NumberBase::Decimal, self)
    }

    /// A bigint literal from its decimal digits, with an optional leading `-`.
    pub fn bigint(&self, decimal: &str) -> Expression<'a> {
        if let Some(digits) = decimal.strip_prefix('-') {
            let positive = Expression::new_big_int_literal(
                SPAN,
                self.str(digits),
                None,
                BigintBase::Decimal,
                self,
            );
            return Expression::new_unary_expression(
                SPAN,
                UnaryOperator::UnaryNegation,
                positive,
                self,
            );
        }
        Expression::new_big_int_literal(SPAN, self.str(decimal), None, BigintBase::Decimal, self)
    }

    pub fn string(&self, value: &str) -> Expression<'a> {
        Expression::new_string_literal(SPAN, self.str(value), None, self)
    }

    /// `import.meta.url`: where the module that runs was loaded from.
    pub fn import_meta_url(&self) -> Expression<'a> {
        self.member(Expression::new_import_meta(SPAN, self), "url")
    }

    pub fn member(&self, object: Expression<'a>, property: &str) -> Expression<'a> {
        if let Ok(index) = property.parse::<u32>() {
            return Expression::new_computed_member_expression(
                SPAN,
                object,
                self.number(f64::from(index)),
                false,
                self,
            );
        }
        if is_identifier_name(property) {
            Expression::new_static_member_expression(
                SPAN,
                object,
                IdentifierName::new(SPAN, self.ident_str(property), self),
                false,
                self,
            )
        } else {
            Expression::new_computed_member_expression(
                SPAN,
                object,
                self.string(property),
                false,
                self,
            )
        }
    }

    /// `a.b.c` from a dotted list of names.
    pub fn path(&self, segments: &[&str]) -> Expression<'a> {
        let mut segments_iter = segments.iter();
        let mut expression = match segments_iter.next() {
            Some(first) => self.ident(first),
            None => return self.undefined(),
        };
        for segment in segments_iter {
            expression = self.member(expression, segment);
        }
        expression
    }

    pub fn index(&self, object: Expression<'a>, index: Expression<'a>) -> Expression<'a> {
        Expression::new_computed_member_expression(SPAN, object, index, false, self)
    }

    pub fn call(
        &self,
        callee: Expression<'a>,
        arguments: impl IntoIterator<Item = Expression<'a>>,
    ) -> Expression<'a> {
        self.call_typed(callee, Vec::new(), arguments)
    }

    /// `callee<types>(arguments)`.
    pub fn call_typed(
        &self,
        callee: Expression<'a>,
        types: Vec<TSType<'a>>,
        arguments: impl IntoIterator<Item = Expression<'a>>,
    ) -> Expression<'a> {
        let arguments = self.vec(arguments.into_iter().map(Argument::from));
        let types = (!types.is_empty())
            .then(|| TSTypeParameterInstantiation::boxed(SPAN, self.vec(types), self));
        Expression::new_call_expression(SPAN, callee, types, arguments, false, self)
    }

    /// `callee(arguments, ...spread)`: the elements of `spread` are separate arguments.
    pub fn call_spreading(
        &self,
        callee: Expression<'a>,
        arguments: impl IntoIterator<Item = Expression<'a>>,
        spread: Expression<'a>,
    ) -> Expression<'a> {
        let arguments = self.vec(
            arguments
                .into_iter()
                .map(Argument::from)
                .chain([Argument::new_spread_element(SPAN, spread, self)]),
        );
        Expression::new_call_expression(SPAN, callee, None, arguments, false, self)
    }

    /// `new callee(arguments)`.
    pub fn construct(
        &self,
        callee: Expression<'a>,
        arguments: impl IntoIterator<Item = Expression<'a>>,
    ) -> Expression<'a> {
        let arguments = self.vec(arguments.into_iter().map(Argument::from));
        Expression::new_new_expression(SPAN, callee, None, arguments, self)
    }

    pub fn binary(
        &self,
        left: Expression<'a>,
        operator: BinaryOperator,
        right: Expression<'a>,
    ) -> Expression<'a> {
        Expression::new_binary_expression(SPAN, left, operator, right, self)
    }

    pub fn logical(
        &self,
        left: Expression<'a>,
        operator: LogicalOperator,
        right: Expression<'a>,
    ) -> Expression<'a> {
        Expression::new_logical_expression(SPAN, left, operator, right, self)
    }

    pub fn unary(&self, operator: UnaryOperator, argument: Expression<'a>) -> Expression<'a> {
        Expression::new_unary_expression(SPAN, operator, argument, self)
    }

    /// `typeof argument`.
    pub fn type_of(&self, argument: Expression<'a>) -> Expression<'a> {
        Expression::new_unary_expression(SPAN, UnaryOperator::Typeof, argument, self)
    }

    pub fn not(&self, argument: Expression<'a>) -> Expression<'a> {
        self.unary(UnaryOperator::LogicalNot, argument)
    }

    pub fn conditional(
        &self,
        test: Expression<'a>,
        consequent: Expression<'a>,
        alternate: Expression<'a>,
    ) -> Expression<'a> {
        Expression::new_conditional_expression(SPAN, test, consequent, alternate, self)
    }

    pub fn array(&self, elements: impl IntoIterator<Item = Expression<'a>>) -> Expression<'a> {
        let elements = self.vec(elements.into_iter().map(ArrayExpressionElement::from));
        Expression::new_array_expression(SPAN, elements, self)
    }

    /// An object literal with plain `key: value` properties, in order.
    pub fn object(
        &self,
        properties: impl IntoIterator<Item = (String, Expression<'a>)>,
    ) -> Expression<'a> {
        let properties = self.vec(
            properties
                .into_iter()
                .map(|(key, value)| self.property(&key, value)),
        );
        Expression::new_object_expression(SPAN, properties, self)
    }

    /// `{ ...first, ...second, ... }`.
    pub fn object_of_spreads(&self, bases: Vec<Expression<'a>>) -> Expression<'a> {
        let properties = bases
            .into_iter()
            .map(|base| ObjectPropertyKind::new_spread_property(SPAN, base, self));
        Expression::new_object_expression(SPAN, self.vec(properties), self)
    }

    /// An object literal that spreads `base` and then overrides properties.
    pub fn object_with_spread(
        &self,
        base: Expression<'a>,
        properties: impl IntoIterator<Item = (String, Expression<'a>)>,
    ) -> Expression<'a> {
        let mut all = vec![ObjectPropertyKind::new_spread_property(SPAN, base, self)];
        all.extend(
            properties
                .into_iter()
                .map(|(key, value)| self.property(&key, value)),
        );
        Expression::new_object_expression(SPAN, self.vec(all), self)
    }

    /// `{ ...first, ...second, ... }`: one object of the members of each.
    pub fn spread(&self, bases: impl IntoIterator<Item = Expression<'a>>) -> Expression<'a> {
        let all: Vec<_> = bases
            .into_iter()
            .map(|base| ObjectPropertyKind::new_spread_property(SPAN, base, self))
            .collect();
        Expression::new_object_expression(SPAN, self.vec(all), self)
    }

    /// `{ ...base, key: value, ..., [computed]: value, ... }`, without the spread where there
    /// is no base.
    pub fn object_with_computed(
        &self,
        base: Option<Expression<'a>>,
        properties: impl IntoIterator<Item = (String, Expression<'a>)>,
        computed: impl IntoIterator<Item = (Expression<'a>, Expression<'a>)>,
    ) -> Expression<'a> {
        let mut all: Vec<_> = base
            .into_iter()
            .map(|base| ObjectPropertyKind::new_spread_property(SPAN, base, self))
            .collect();
        all.extend(
            properties
                .into_iter()
                .map(|(key, value)| self.property(&key, value)),
        );
        all.extend(computed.into_iter().map(|(key, value)| {
            ObjectPropertyKind::new_object_property(
                SPAN,
                PropertyKind::Init,
                PropertyKey::from(key),
                value,
                false,
                false,
                true,
                self,
            )
        }));
        Expression::new_object_expression(SPAN, self.vec(all), self)
    }

    fn property(&self, key: &str, value: Expression<'a>) -> ObjectPropertyKind<'a> {
        ObjectPropertyKind::new_object_property(
            SPAN,
            PropertyKind::Init,
            self.property_key(key),
            value,
            false,
            false,
            false,
            self,
        )
    }

    pub fn property_key(&self, key: &str) -> PropertyKey<'a> {
        if is_identifier_name(key) {
            PropertyKey::new_static_identifier(SPAN, self.ident_str(key), self)
        } else if let Ok(index) = key.parse::<u32>() {
            PropertyKey::new_numeric_literal(
                SPAN,
                f64::from(index),
                None,
                NumberBase::Decimal,
                self,
            )
        } else {
            PropertyKey::new_string_literal(SPAN, self.str(key), None, self)
        }
    }

    pub fn arrow(
        &self,
        params: Vec<Param<'a>>,
        return_type: Option<TSType<'a>>,
        body: Vec<Statement<'a>>,
    ) -> Expression<'a> {
        Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            self.formal_parameters(params),
            return_type.map(|ty| TSTypeAnnotation::boxed(SPAN, ty, self)),
            ArrowFunctionBody::new_function_body(SPAN, [], self.vec(body), self),
            self,
        )
    }

    pub fn arrow_expr(&self, params: Vec<Param<'a>>, body: Expression<'a>) -> Expression<'a> {
        self.generic_arrow_expr(&[], params, body)
    }

    /// `<T, ...>(params) => body`.
    pub fn generic_arrow_expr(
        &self,
        type_params: &[String],
        params: Vec<Param<'a>>,
        body: Expression<'a>,
    ) -> Expression<'a> {
        self.typed_arrow_expr(type_params, params, None, body)
    }

    /// `<T, ...>(params): return_type => { body }`.
    pub fn generic_arrow(
        &self,
        type_params: &[String],
        params: Vec<Param<'a>>,
        return_type: TSType<'a>,
        body: Vec<Statement<'a>>,
    ) -> Expression<'a> {
        Expression::new_arrow_function_expression(
            SPAN,
            false,
            self.type_parameters(type_params),
            self.formal_parameters(params),
            Some(TSTypeAnnotation::boxed(SPAN, return_type, self)),
            ArrowFunctionBody::new_function_body(SPAN, [], self.vec(body), self),
            self,
        )
    }

    /// `<T, ...>(params): return_type => body`.
    pub fn typed_arrow_expr(
        &self,
        type_params: &[String],
        params: Vec<Param<'a>>,
        return_type: Option<TSType<'a>>,
        body: Expression<'a>,
    ) -> Expression<'a> {
        self.constrained_arrow_expr(
            TypeParam::unconstrained(type_params),
            params,
            return_type,
            body,
        )
    }

    /// An arrow function that returns `body`, generic at `type_params`, each with its constraint.
    pub fn constrained_arrow_expr(
        &self,
        type_params: Vec<TypeParam<'a>>,
        params: Vec<Param<'a>>,
        return_type: Option<TSType<'a>>,
        body: Expression<'a>,
    ) -> Expression<'a> {
        let body =
            ArrowFunctionBody::new_function_body(SPAN, [], self.vec([self.ret(Some(body))]), self);
        Expression::new_arrow_function_expression(
            SPAN,
            false,
            self.constrained_type_parameters(type_params),
            self.formal_parameters(params),
            return_type.map(|ty| TSTypeAnnotation::boxed(SPAN, ty, self)),
            body,
            self,
        )
    }

    pub fn function_expr(&self, function: Function<'a>) -> Expression<'a> {
        Expression::new_function_expression(
            SPAN,
            FunctionType::FunctionExpression,
            None,
            false,
            false,
            false,
            self.constrained_type_parameters(function.type_params),
            None,
            self.formal_parameters(function.params),
            Some(TSTypeAnnotation::boxed(SPAN, function.return_type, self)),
            Some(FunctionBody::boxed(SPAN, [], self.vec(function.body), self)),
            self,
        )
    }

    /// `function* (params) { body }`.
    pub fn generator_expr(
        &self,
        params: Vec<Param<'a>>,
        return_type: Option<TSType<'a>>,
        body: Vec<Statement<'a>>,
    ) -> Expression<'a> {
        Expression::new_function_expression(
            SPAN,
            FunctionType::FunctionExpression,
            None,
            true,
            false,
            false,
            None,
            None,
            self.formal_parameters(params),
            return_type.map(|ty| TSTypeAnnotation::boxed(SPAN, ty, self)),
            Some(FunctionBody::boxed(SPAN, [], self.vec(body), self)),
            self,
        )
    }

    /// `yield argument`.
    pub fn yield_expr(&self, argument: Expression<'a>) -> Expression<'a> {
        Expression::new_yield_expression(SPAN, false, Some(argument), self)
    }

    pub fn assign(&self, target: AssignmentTarget<'a>, value: Expression<'a>) -> Expression<'a> {
        Expression::new_assignment_expression(SPAN, AssignmentOperator::Assign, target, value, self)
    }

    pub fn target_ident(&self, name: &str) -> AssignmentTarget<'a> {
        AssignmentTarget::new_assignment_target_identifier(SPAN, self.ident_str(name), self)
    }

    pub fn target_member(&self, object: Expression<'a>, property: &str) -> AssignmentTarget<'a> {
        if let Ok(index) = property.parse::<u32>() {
            return self.target_index(object, self.number(f64::from(index)));
        }
        if is_identifier_name(property) {
            AssignmentTarget::from(SimpleAssignmentTarget::new_static_member_expression(
                SPAN,
                object,
                IdentifierName::new(SPAN, self.ident_str(property), self),
                false,
                self,
            ))
        } else {
            self.target_index(object, self.string(property))
        }
    }

    pub fn target_index(
        &self,
        object: Expression<'a>,
        index: Expression<'a>,
    ) -> AssignmentTarget<'a> {
        AssignmentTarget::from(SimpleAssignmentTarget::new_computed_member_expression(
            SPAN, object, index, false, self,
        ))
    }

    pub fn sequence(
        &self,
        expressions: impl IntoIterator<Item = Expression<'a>>,
    ) -> Expression<'a> {
        Expression::new_sequence_expression(SPAN, self.vec(expressions), self)
    }
}
