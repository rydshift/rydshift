//! A generic function of the crate named as a value.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::Positional;

impl<'a> TsCodegen<'_, 'a> {
    /// A generic function of the crate as a value. One that is handed nothing for its generics
    /// is the function itself; any other is a function that hands them over.
    pub(super) fn function_value(&self, call: &Call, ty: &Type, span: SpanId) -> JsExpression<'a> {
        let CallItem::Function(symbol) = &call.item else {
            return self.rejected(span, "rydshift: a function value that is not a function");
        };
        let handed = self.generic_arguments(call, *symbol, span);
        let has_glue_parameters = self.index.function(*symbol).is_some_and(|declaration| {
            declaration
                .parent_generics
                .map(Self::glue_parameter_count)
                .unwrap_or_default()
                .saturating_add(Self::glue_parameter_count(&declaration.function.generics))
                > 0
        });
        if handed.is_empty() && !has_glue_parameters && call.caller != Some(CallerLocation::Handed)
        {
            return self.symbol(*symbol, span);
        }
        let Type::Function { params, output, .. } = ty else {
            return self.rejected(span, "rydshift: function value without a function type");
        };
        let mut parameters: Vec<_> = params
            .iter()
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: Positional::Argument.name(index),
                ty: Some(self.compile_type(ty)),
                optional: false,
            })
            .collect();
        if call.caller == Some(CallerLocation::Handed) {
            let mut call_site = self.caller_param();
            call_site.name = "callSite".to_owned();
            parameters.push(call_site);
            parameters.push(self.caller_param());
        }
        let values: Vec<_> = parameters
            .iter()
            .take(params.len())
            .map(|parameter| self.js.ident(&parameter.name))
            .chain(handed)
            .collect();
        let called = self.js.call_typed(
            self.symbol(*symbol, span),
            self.explicit_type_arguments(call, *symbol, params, output),
            values,
        );
        let declared = self
            .index
            .function(*symbol)
            .map(|callee| &callee.function.output);
        let called = self.given_as_declared(called, declared, output);
        self.js.arrow(
            parameters,
            Some(self.compile_type(output)),
            vec![self.js.ret(Some(called))],
        )
    }
}
