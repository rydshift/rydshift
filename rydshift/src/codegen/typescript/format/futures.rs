//! The future and task operations async code is lowered to, and `future::ready`.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};

use super::super::TsCodegen;
use super::super::runtime::dynamic::DynField;
use super::super::runtime::javascript::{AdtField, PollVariant};
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::{FutureMethod, RuntimeValue};
use crate::ir::call::{Proof, ProofSource};
use crate::ir::expression::Expression;
use crate::ir::std_item::future::FutureFunction;
use crate::ir::symbol::SpanId;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn future_call(
        &self,
        function: FutureFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match function {
            FutureFunction::IntoFuture => match values.next() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: IntoFuture::into_future without a value"),
            },
            FutureFunction::Poll
                if impls
                    .first()
                    .is_some_and(|proof| matches!(proof.source, ProofSource::Vtable { .. })) =>
            {
                let (Some(future), Some(receiver)) = (values.next(), arguments.first()) else {
                    return self.rejected(span, "rydshift: Future::poll without a future");
                };
                let object = self.spill("dyn", future, &receiver.ty);
                let poll = js.member(
                    js.member(js.ident(&object), DynField::Vtable.as_str()),
                    TraitMethod::Poll.as_str(),
                );
                js.call(
                    poll,
                    std::iter::once(js.member(js.ident(&object), DynField::Data.as_str()))
                        .chain(values),
                )
            }
            FutureFunction::Poll => {
                let record = match impls
                    .first()
                    .and_then(|proof| self.trait_record(proof, span))
                {
                    Some(record) => record,
                    None => {
                        self.runtime_member(RuntimeValue::Future, FutureMethod::Record.as_str())
                    }
                };
                self.js
                    .call(self.js.member(record, TraitMethod::Poll.as_str()), values)
            }
            FutureFunction::PinNewUnchecked | FutureFunction::GetContext => {
                match values.next_back() {
                    Some(value) => value,
                    None => self.rejected(
                        span,
                        "rydshift: transparent future operation without a value",
                    ),
                }
            }
            FutureFunction::BoxPin | FutureFunction::PinAsMut => match values.next_back() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: transparent pin operation without a value"),
            },
            FutureFunction::WakerNoop => self.js.call(
                self.runtime_member(RuntimeValue::Waker, FutureMethod::Noop.as_str()),
                [],
            ),
            FutureFunction::ContextFromWaker => self.js.call(
                self.runtime_member(RuntimeValue::Context, FutureMethod::FromWaker.as_str()),
                values,
            ),
            FutureFunction::ContextWaker => values.next().map_or_else(
                || self.rejected(span, "rydshift: Context::waker without a context"),
                |context| {
                    let context = self.js.call(self.runtime(RuntimeValue::Deref), [context]);
                    self.js.member(context, FutureMethod::Waker.as_str())
                },
            ),
            FutureFunction::WakerWake => self.js.call(
                self.runtime_member(RuntimeValue::Waker, FutureMethod::Wake.as_str()),
                values.map(|waker| self.js.call(self.runtime(RuntimeValue::Deref), [waker])),
            ),
            FutureFunction::ThreadYield => self.js.undefined(),
            // What it holds is dropped with it when it is dropped unpolled.
            FutureFunction::Ready => {
                let glue = arguments
                    .first()
                    .and_then(|value| self.drop_function(&value.ty, span));
                self.js.call(
                    self.runtime_member(RuntimeValue::Future, FutureMethod::Ready.as_str()),
                    values.chain(glue),
                )
            }
            tested @ (FutureFunction::PollIsReady | FutureFunction::PollIsPending) => {
                let Some(polled) = values.next() else {
                    return self.rejected(span, "rydshift: a poll test without its value");
                };
                let variant = if tested == FutureFunction::PollIsReady {
                    PollVariant::Ready
                } else {
                    PollVariant::Pending
                };
                js.binary(
                    js.member(
                        js.call(self.runtime(RuntimeValue::Deref), [polled]),
                        AdtField::Tag.as_str(),
                    ),
                    BinaryOperator::StrictEquality,
                    js.string(variant.as_str()),
                )
            }
        }
    }
}
