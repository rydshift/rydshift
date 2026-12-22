//! The type of a closure as the program calls it, and as the runtime calls it in its place.

use oxc_ast::ast::TSType;
use rydshift_ir::crossing::{CrossingStep, IntegerSite};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::javascript::CallableMember;
use super::super::runtime::types::RuntimeType;
use crate::locations::caller_parameter;

impl<'a> TsCodegen<'_, 'a> {
    /// The type of what a callable that takes a `param` is called with: the value, for an addressed
    /// reference, where the standard library calls it.
    pub(super) fn called_with_type(&self, param: &Type) -> TSType<'a> {
        match param {
            Type::Reference { pointee, .. }
                if self.valued_callables.get() && self.addressed_reference(param) =>
            {
                self.compile_type(pointee)
            }
            _ => self.taken_type(param),
        }
    }

    /// A function of `params` giving `output`, as a call of a closure is written: the caller's
    /// locations last, which a closure that tracks nothing ignores. A method signature checks
    /// its parameters both ways, so a callable that ignores the optional locations or keeps a
    /// generic reference in either form still fits.
    pub(super) fn call_type(&self, params: Vec<TSType<'a>>, output: TSType<'a>) -> TSType<'a> {
        let js = &self.js;
        let mut parameters: Vec<JsParam<'a>> = params
            .into_iter()
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: format!("arg{index}"),
                ty: Some(ty),
                optional: false,
            })
            .collect();
        for name in [caller_parameter(), "traitCaller".to_owned()] {
            parameters.push(JsParam {
                name,
                ty: Some(self.runtime_type(RuntimeType::Location)),
                optional: true,
            });
        }
        let member = CallableMember::Call.as_str();
        js.ty_indexed(
            js.ty_literal(vec![js.method_signature(
                member,
                Vec::new(),
                parameters,
                output,
            )]),
            js.ty_string_literal(member),
        )
    }

    /// The function the runtime calls in place of a closure of `params` giving `output`: what
    /// `sites` cross, a parameter or what it gives, as the runtime holds it, and the rest as the
    /// crate does.
    pub(crate) fn crossed_call_type(
        &self,
        params: &[Type],
        output: &Type,
        sites: &[IntegerSite],
    ) -> TSType<'a> {
        let crossed =
            |step: CrossingStep| sites.iter().any(|site| site.steps.first() == Some(&step));
        let held = |ty: &Type, runtime: bool| {
            let outer = self.runtime_held.replace(runtime);
            let written = self.compile_type(ty);
            self.runtime_held.set(outer);
            written
        };
        let of = params.len();
        let taken = params
            .iter()
            .enumerate()
            .map(|(index, param)| held(param, crossed(CrossingStep::Argument { index, of })))
            .collect();
        self.call_type(taken, held(output, crossed(CrossingStep::Returned)))
    }
}
