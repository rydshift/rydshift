//! Functions as values. Any code may call one, and hand it a mutable reference as a reference
//! object where the function's own code holds the object: the value is a function that takes
//! either, and gives what the function's caller holds.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::host::functions::plain_function;
use super::super::super::js::Param as JsParam;
use super::super::super::names::Positional;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::ClosureMethod;
use super::TraitFunctionValue;

/// A function of the program's made a value.
#[derive(Clone, Copy)]
struct FunctionValue<'v> {
    ty: &'v Type,
    /// What the function declares it gives.
    output: Option<&'v Type>,
    /// The caller's location a call of the value hands, where it hands one.
    caller: Option<CallerLocation>,
    span: SpanId,
}

impl<'a> TsCodegen<'_, 'a> {
    /// The function of the crate `call` names as the value `expression` is.
    pub(in crate::expressions) fn function_item(
        &self,
        call: &Call,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let (ty, span) = (&expression.ty, expression.span);
        let value = FunctionValue {
            ty,
            output: self.declared_output(call),
            caller: call.caller,
            span,
        };
        let made = if self.takes_either(value) {
            self.hoisted_value(span, ty, || {
                self.taking_either(self.function_value(call, ty, span), value)
            })
        } else {
            // The function itself is registered by its key; a function that hands it what it is
            // called at is the same function wherever code of no type parameters makes it.
            let named = matches!(call.item, CallItem::Function(symbol)
                if plain_function(self.index, symbol))
                && call.caller != Some(CallerLocation::Handed);
            if named {
                self.function_value(call, ty, span)
            } else {
                self.hoisted_value(span, ty, || self.function_value(call, ty, span))
            }
        };
        match &call.item {
            CallItem::Function(symbol) => self.function_as_value(made, *symbol, span),
            CallItem::TraitMethod { .. } | CallItem::Std(_) | CallItem::Host(_) => made,
        }
    }

    /// The trait's method `function` as the value `expression` is.
    pub(in crate::expressions) fn trait_function_item(
        &self,
        function: TraitFunctionValue<'_>,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let (ty, span) = (&expression.ty, expression.span);
        let value = FunctionValue {
            ty,
            output: self
                .declared_method(function.method)
                .map(|(_, declared)| &declared.output),
            caller: function.caller,
            span,
        };
        self.hoisted_value(span, ty, || {
            let function = self.trait_function(function, ty, span);
            if self.takes_either(value) {
                self.taking_either(function, value)
            } else {
                function
            }
        })
    }

    /// What the function `call` names declares it gives.
    fn declared_output(&self, call: &Call) -> Option<&Type> {
        match &call.item {
            CallItem::Function(symbol) => self
                .index
                .function(*symbol)
                .map(|callee| &callee.function.output),
            CallItem::Std(_) | CallItem::Host(_) | CallItem::TraitMethod { .. } => None,
        }
    }

    /// `called`, what the function a function value is made of gives, typed as the value says it:
    /// what makes the value one that takes either turns it.
    pub(in crate::expressions) fn given_as_declared(
        &self,
        called: JsExpression<'a>,
        declared: Option<&Type>,
        output: &Type,
    ) -> JsExpression<'a> {
        if declared.is_some_and(|declared| self.gives_made_reference(declared, output)) {
            self.retyped(called, output)
        } else {
            called
        }
    }

    /// Whether the function value is handed or gives a mutable reference the two sides of its
    /// call may hold unlike.
    fn takes_either(&self, value: FunctionValue<'_>) -> bool {
        let Type::Function { params, output, .. } = value.ty else {
            return false;
        };
        // The standard library hands what its caller holds, and gives on what the function gives.
        let handed_by_any = !self.standard_callables.borrow().contains(&value.span)
            && params
                .iter()
                .any(|param| self.may_hold_made_reference(param));
        handed_by_any
            || value
                .output
                .is_some_and(|declared| self.gives_made_reference(declared, output))
    }

    /// `function`, the function value `value` says, as one that takes each reference in either
    /// form. One function has one such function.
    fn taking_either(
        &self,
        function: JsExpression<'a>,
        value: FunctionValue<'_>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Type::Function { params, output, .. } = value.ty else {
            return function;
        };
        let called = self.temp("function");
        let mut handed: Vec<_> = params
            .iter()
            .enumerate()
            .map(|(index, param)| JsParam {
                name: Positional::Argument.name(index),
                ty: Some(self.taken_type(param)),
                optional: false,
            })
            .collect();
        if value.caller == Some(CallerLocation::Handed) {
            let mut call_site = self.caller_param();
            call_site.name = "callSite".to_owned();
            handed.push(call_site);
            handed.push(self.caller_param());
        }
        let mut given = None;
        let mut body = self.collect(|| {
            let arguments: Vec<_> = handed
                .iter()
                .enumerate()
                .map(|(index, param)| {
                    let argument = js.ident(&param.name);
                    match params.get(index) {
                        Some(ty) if self.may_hold_made_reference(ty) => {
                            self.taken_from_any(self.retyped(argument, ty), ty, value.span)
                        }
                        Some(_) | None => argument,
                    }
                })
                .collect();
            let made = js.call(js.ident(&called), arguments);
            given = Some(match value.output {
                Some(declared) => self.given_by_generic(made, Some(declared), output, value.span),
                None => made,
            });
        });
        body.push(js.ret(given));
        let wrapped = js.arrow(handed, Some(self.compile_type(output)), body);
        js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::Adapted.as_str()),
            [
                function,
                js.arrow_expr(
                    vec![JsParam {
                        name: called,
                        ty: None,
                        optional: false,
                    }],
                    wrapped,
                ),
            ],
        )
    }
}
