//! What a JavaScript caller gets of a function that gives a future: a promise of what the
//! future gives, which the runtime drives on the event loop. Rust's callers get the future.

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::{Function as JsFunction, Param as JsParam, TypeParam};
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::JavaScriptGlobal;
use super::super::runtime::methods::FutureMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// The function a JavaScript caller calls in place of `function`, whose generated form is
    /// `generated` and which `callee` names: it takes what `generated` takes, and gives a
    /// promise of what the future gives.
    pub(super) fn promised_function(
        &self,
        function: &Function,
        generated: &JsFunction<'a>,
        callee: JsExpression<'a>,
    ) -> Option<JsFunction<'a>> {
        let js = &self.js;
        let Type::Std(StdType::Future, parts) = &function.output else {
            return None;
        };
        let output = self.compile_type(parts.first()?);
        let type_params: Vec<TypeParam<'a>> = generated
            .type_params
            .iter()
            .map(|param| TypeParam {
                default: None,
                name: param.name.clone(),
                constraint: param
                    .constraint
                    .as_ref()
                    .map(|constraint| constraint.clone_in(js.allocator())),
            })
            .collect();
        let params: Vec<JsParam<'a>> = generated
            .params
            .iter()
            .map(|param| JsParam {
                name: param.name.clone(),
                ty: param.ty.as_ref().map(|ty| ty.clone_in(js.allocator())),
                optional: param.optional,
            })
            .collect();
        let call = js.call_typed(
            callee,
            type_params
                .iter()
                .map(|param| js.ty_ref(&param.name, Vec::new()))
                .collect(),
            params.iter().map(|param| js.ident(&param.name)),
        );
        let promised = js.call(
            self.runtime_member(RuntimeValue::Future, FutureMethod::Promise.as_str()),
            [call],
        );
        Some(JsFunction {
            type_params,
            params,
            return_type: js.ty_ref(JavaScriptGlobal::Promise.as_str(), vec![output]),
            body: vec![js.ret(Some(promised))],
        })
    }
}
