//! `task::Wake`, and the wakers made of what an `Arc` shares.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::std_methods::WakeMethod;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::methods::FutureMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `function` of the runtime's wakers.
    pub(crate) fn waker_call(
        &self,
        function: FutureMethod,
        values: impl IntoIterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Waker, function.as_str()),
            values,
        )
    }

    /// The wakers `values`, references to them, are read through.
    pub(crate) fn waker_reads(
        &self,
        values: impl Iterator<Item = JsExpression<'a>>,
    ) -> Vec<JsExpression<'a>> {
        values
            .map(|waker| self.js.call(self.runtime(RuntimeValue::Deref), [waker]))
            .collect()
    }

    /// A call of `method` of the `Wake` `proof` proves: `wake_by_ref` is the impl's own or, where
    /// it writes none, the trait's.
    pub(super) fn wake_call(
        &self,
        method: WakeMethod,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        let values = self.operands(arguments);
        match method {
            WakeMethod::Wake => self
                .js
                .call(self.js.member(record, FutureMethod::Wake.as_str()), values),
            WakeMethod::WakeByRef => self.waker_call(
                FutureMethod::WakeByRef,
                std::iter::once(record).chain(values),
            ),
        }
    }

    /// `value`, an `Arc` of a `held`, made the waker or the raw waker `made` by the `From` that
    /// `impls` prove, or an `Rc` made a local waker or a raw one by its `LocalWake`. What it holds
    /// is dropped with the last of its wakers and references.
    pub(crate) fn shared_waker(
        &self,
        made: StdType,
        value: JsExpression<'a>,
        held: Option<&Type>,
        impls: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let wake = impls
            .iter()
            .flat_map(|proof| proof.nested.iter())
            .find(|nested| {
                matches!(
                    nested.trait_ref.trait_id,
                    TraitId::Std(StdTrait::Wake | StdTrait::LocalWake)
                )
            });
        let Some(wake) = wake else {
            return self.rejected(span, "rydshift: a waker of an `Arc` without its `Wake`");
        };
        let Some(record) = self.trait_record(wake, span) else {
            return self.js.undefined();
        };
        let local = wake.trait_ref.trait_id == TraitId::Std(StdTrait::LocalWake);
        let function = match (made == StdType::RawWaker, local) {
            (true, false) => FutureMethod::RawOfShared,
            (false, false) => FutureMethod::OfShared,
            (true, true) => FutureMethod::RawOfLocalShared,
            (false, true) => FutureMethod::OfLocalShared,
        };
        self.waker_call(
            function,
            [record, value]
                .into_iter()
                .chain(held.and_then(|held| self.drop_function(held))),
        )
    }
}
