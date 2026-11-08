//! JavaScript function and arrow expression constructors.

use oxc_ast::ast::{
    ArrowFunctionBody, Expression, FunctionBody, FunctionType, ObjectPropertyKind, PropertyKind,
    Statement, TSType, TSTypeAnnotation,
};
use oxc_span::SPAN;

use super::{Accessor, Function, Js, Param, TypeParam};

impl<'a> Js<'a> {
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

    /// An object literal whose every property reads and writes elsewhere: a getter giving each
    /// accessor's `read`, and, for one that has it, a setter that hands `write` the value
    /// written as its parameter.
    pub fn accessor_object(&self, accessors: Vec<Accessor<'a>>) -> Expression<'a> {
        let mut properties = Vec::new();
        for accessor in accessors {
            let getter = self.accessor_function(Vec::new(), vec![self.ret(Some(accessor.read))]);
            properties.push(ObjectPropertyKind::new_object_property(
                SPAN,
                PropertyKind::Get,
                self.property_key(&accessor.key),
                getter,
                false,
                false,
                false,
                self,
            ));
            if let Some((written, write)) = accessor.write {
                let setter = self.accessor_function(vec![written], vec![self.expr_stmt(write)]);
                properties.push(ObjectPropertyKind::new_object_property(
                    SPAN,
                    PropertyKind::Set,
                    self.property_key(&accessor.key),
                    setter,
                    false,
                    false,
                    false,
                    self,
                ));
            }
        }
        Expression::new_object_expression(SPAN, self.vec(properties), self)
    }

    fn accessor_function(
        &self,
        params: Vec<Param<'a>>,
        body: Vec<Statement<'a>>,
    ) -> Expression<'a> {
        Expression::new_function_expression(
            SPAN,
            FunctionType::FunctionExpression,
            None,
            false,
            false,
            false,
            None,
            None,
            self.formal_parameters(params),
            None,
            Some(FunctionBody::boxed(SPAN, [], self.vec(body), self)),
            self,
        )
    }

    /// `yield argument`.
    pub fn yield_expr(&self, argument: Expression<'a>) -> Expression<'a> {
        Expression::new_yield_expression(SPAN, false, Some(argument), self)
    }
}
