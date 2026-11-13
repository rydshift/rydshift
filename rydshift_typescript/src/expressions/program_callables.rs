//! A value of a type of the program's that implements the function traits, handed to generic code
//! that takes it as a function: the function that calls the impl's method the bound names, handed
//! the value and the tuple of what it takes, as Rust's call of it does.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::{Positional, value_case};

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `ty`, as the function generic code takes where `ty` is a type of the program's
    /// that implements a function trait the call's proofs select; `value` itself otherwise.
    pub(super) fn program_callable(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        call: &Call,
        span: SpanId,
    ) -> JsExpression<'a> {
        let held = ty.peel_references();
        if !matches!(held, Type::Adt(..)) {
            return value;
        }
        let Some((proof, method)) = call.proofs.iter().find_map(|proof| {
            let method = match proof.trait_ref.trait_id {
                TraitId::Std(StdTrait::Fn) => "call",
                TraitId::Std(StdTrait::FnMut) => "call_mut",
                TraitId::Std(StdTrait::FnOnce) => "call_once",
                TraitId::Std(_) | TraitId::User(_) => return None,
            };
            (proof.trait_ref.self_ty.peel_references() == held).then_some((proof, method))
        }) else {
            return value;
        };
        let Some(record) = self.trait_record(proof, span) else {
            return value;
        };
        let taken = match proof.trait_ref.arguments.first() {
            Some(Type::Tuple(parts)) => parts.as_slice(),
            Some(_) | None => &[],
        };
        let held_value = self.spill("callable", value, ty);
        let params: Vec<JsParam<'a>> = taken
            .iter()
            .enumerate()
            .map(|(index, part)| JsParam {
                name: Positional::Argument.name(index),
                ty: Some(self.compile_type(part)),
                optional: false,
            })
            .collect();
        let handed = self
            .js
            .array((0..taken.len()).map(|index| self.js.ident(&Positional::Argument.name(index))));
        let called = self.js.call(
            self.js.member(record, &value_case(method)),
            [self.js.ident(&held_value), handed],
        );
        self.js.arrow_expr(params, called)
    }
}
