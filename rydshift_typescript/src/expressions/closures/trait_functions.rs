//! A method of a trait made a value: a function that calls the method its record holds.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{MethodArguments, Proof};
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::names::value_case;
use super::super::trait_calls::OwnArguments;

/// A method of a trait as a value, and where it reports a panic where it tracks its caller.
pub(crate) struct TraitFunctionValue<'value> {
    pub method: SymbolId,
    pub proof: &'value Proof,
    pub own: &'value MethodArguments,
    pub caller: Option<CallerLocation>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn trait_function(
        &self,
        value: TraitFunctionValue<'_>,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let TraitFunctionValue {
            method,
            proof,
            own,
            caller,
        } = value;
        let Type::Function { params, output, .. } = ty else {
            return self.rejected(
                span,
                "rydshift: trait function value without a function type",
            );
        };
        let member = match self.krate.symbols.get(method) {
            Some(symbol) => value_case(&symbol.name),
            None => return self.rejected(span, "rydshift: trait method without its name"),
        };
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        let mut parameters: Vec<_> = params
            .iter()
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: format!("argument{index}"),
                ty: Some(self.compile_type(ty)),
                optional: false,
            })
            .collect();
        if caller == Some(CallerLocation::Handed) {
            let mut call_site = self.caller_param();
            call_site.name = "callSite".to_owned();
            parameters.push(call_site);
            parameters.push(self.caller_param());
        }
        let handed: Vec<&Type> = params.iter().collect();
        let taken = parameters
            .iter()
            .take(params.len())
            .map(|parameter| self.js.ident(&parameter.name))
            .collect();
        let generics = self.method_generic_arguments(
            proof.trait_ref.trait_id,
            method,
            OwnArguments {
                const_arguments: &own.const_arguments,
                proofs: &own.proofs,
                layouts: own.layouts,
                // Where the value's use says a method that tracks its caller reports a panic.
                caller,
                type_arguments: &own.type_arguments,
                call: None,
            },
            span,
        );
        let declared = self
            .declared_method(method)
            .map(|(_, declared)| &declared.output);
        // What converts an argument is written where the value is called.
        let mut given = None;
        let mut body = self.collect(|| {
            let called = (proof, method, own.proofs.as_slice());
            let mut arguments = self.method_value_arguments(taken, called, &handed, span);
            arguments.extend(generics);
            let value = self.js.call(self.js.member(record, &member), arguments);
            let value = self.given_method_cow(value, (method, &own.proofs), output, span);
            given = Some(self.given_as_declared(value, declared, output));
        });
        body.push(self.js.ret(given));
        self.js
            .arrow(parameters, Some(self.compile_type(output)), body)
    }
}
