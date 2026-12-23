//! The future and task operations async code is lowered to, and `future::ready`.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::ProofSource;
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::addressed::boxes::PinnedPlace;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;
use super::super::runtime::javascript::AdtField;
use super::super::runtime::methods::FutureMethod;
use super::super::runtime::poll::PollMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::StdCall;

impl<'a> TsCodegen<'_, 'a> {
    /// A future's function. A poll hands where it is called to the runtime's future, whose
    /// `#[track_caller]` async body reports it; an impl of the crate's takes none.
    pub(super) fn future_call(
        &self,
        function: FutureFunction,
        call: StdCall<'_>,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let StdCall {
            impls,
            caller,
            layouts,
            ..
        } = call;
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
                self.caller_consumed.set(true);
                let object = self.spill("dyn", future, &receiver.ty);
                // A future that is a supertrait of the object's trait has its record of its own.
                let holder = impls.first().and_then(|proof| {
                    let ProofSource::Vtable { supertraits, .. } = &proof.source else {
                        return None;
                    };
                    self.vtable_holder(
                        js.ident(&object),
                        &proof.trait_ref.self_ty,
                        supertraits,
                        span,
                    )
                });
                let Some(holder) = holder else {
                    return js.undefined();
                };
                let poll = js.member(holder, TraitMethod::Poll.as_str());
                js.call(
                    poll,
                    std::iter::once(js.member(js.ident(&object), DynField::Data.as_str()))
                        .chain(values),
                )
            }
            // An `AssertUnwindSafe` polls the future it holds at `0`, by that future's impl.
            FutureFunction::Poll
                if impls.first().is_some_and(|proof| {
                    matches!(
                        proof.trait_ref.self_ty.peel_references(),
                        Type::Std(StdType::AssertUnwindSafe, _)
                    )
                }) =>
            {
                let Some(pinned) = values.next() else {
                    return self.rejected(span, "rydshift: Future::poll without a future");
                };
                let held = impls
                    .first()
                    .and_then(|proof| {
                        proof
                            .nested
                            .iter()
                            .find(|nested| nested.trait_ref.trait_id == proof.trait_ref.trait_id)
                    })
                    .and_then(|proof| self.trait_record(proof, span));
                let record = held.unwrap_or_else(|| {
                    self.runtime_member(RuntimeValue::Future, FutureMethod::Record.as_str())
                });
                js.call(
                    js.member(record, TraitMethod::Poll.as_str()),
                    std::iter::once(js.member(pinned, "0"))
                        .chain(values)
                        .chain(self.handed_caller(caller, span)),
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
                let own_impl = impls
                    .first()
                    .is_some_and(|proof| matches!(proof.source, ProofSource::Local(_)));
                let location = if own_impl {
                    self.caller_consumed.set(true);
                    None
                } else {
                    self.handed_caller(caller, span)
                };
                self.js.call(
                    self.js.member(record, TraitMethod::Poll.as_str()),
                    values.chain(location),
                )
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
            // A shared pin is the shared reference it pins: what a `&mut` of a value refers to.
            FutureFunction::PinAsRef => {
                let Some(value) = values.next_back() else {
                    return self
                        .rejected(span, "rydshift: transparent pin operation without a value");
                };
                match arguments.first().and_then(|pin| self.placed_pin(pin)) {
                    Some(PinnedPlace::Kept) => return value,
                    Some(PinnedPlace::Celled) => {
                        return js.call(self.runtime_member(RuntimeValue::Ptr, "boxLent"), [value]);
                    }
                    Some(PinnedPlace::Unread) => {
                        return js
                            .call(self.runtime_member(RuntimeValue::Ptr, "valuePart"), [value]);
                    }
                    None => {}
                }
                let through_mutable = arguments.first().is_some_and(|pin| {
                    matches!(
                        pin.ty.peel_references(),
                        Type::Std(StdType::Pin, pinned)
                            if matches!(pinned.first(), Some(Type::Reference { mutable: true, .. }))
                    )
                });
                if through_mutable {
                    js.call(self.runtime(RuntimeValue::Deref), [value])
                } else {
                    value
                }
            }
            FutureFunction::PinAsMut => {
                // A box that is a cell is the place of what it holds.
                if let Some(pin) = arguments.first()
                    && self.celled_box_type(pin.ty.peel_references())
                {
                    return match values.next_back() {
                        Some(boxed) => self.box_lent(boxed, pin.ty.peel_references()),
                        None => self
                            .rejected(span, "rydshift: transparent pin operation without a value"),
                    };
                }
                if let Some(receiver) = arguments.first()
                    && matches!(
                        receiver.ty.peel_references(),
                        Type::Std(StdType::Pin, pinned)
                            if matches!(
                                pinned.first(),
                                Some(Type::Std(StdType::Box, held))
                                    if held.first().is_some_and(|inner| self.reference_is_boxed(inner))
                            )
                    )
                {
                    return self.boxed_mutable_borrow(receiver, span);
                }
                match values.next_back() {
                    Some(value) => value,
                    None => {
                        self.rejected(span, "rydshift: transparent pin operation without a value")
                    }
                }
            }
            FutureFunction::BoxPin => match (values.next_back(), arguments.first()) {
                (Some(value), Some(held)) => self.made_box(value, &held.ty, layouts, span),
                _ => self.rejected(span, "rydshift: transparent pin operation without a value"),
            },
            FutureFunction::PinIntoInner => match values.next_back() {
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
            FutureFunction::ContextLocalWaker => {
                self.context_call(FutureMethod::LocalWaker, values, span)
            }
            FutureFunction::ContextExt => self.context_call(FutureMethod::Ext, values, span),
            FutureFunction::ContextBuilderFrom => {
                let Some(context) = values.next() else {
                    return self.rejected(span, "rydshift: ContextBuilder::from without a context");
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::ContextBuilder, FutureMethod::Of.as_str()),
                    [self.js.call(self.runtime(RuntimeValue::Deref), [context])],
                )
            }
            FutureFunction::ContextBuilderFromWaker => {
                self.builder_call(FutureMethod::FromWaker, values)
            }
            FutureFunction::ContextBuilderWaker => {
                self.builder_call(FutureMethod::WithWaker, values)
            }
            FutureFunction::ContextBuilderLocalWaker => {
                self.builder_call(FutureMethod::WithLocalWaker, values)
            }
            FutureFunction::ContextBuilderExt => self.builder_call(FutureMethod::WithExt, values),
            FutureFunction::ContextBuilderBuild => self.builder_call(FutureMethod::Build, values),
            FutureFunction::WakerWake => self.js.call(
                self.runtime_member(RuntimeValue::Waker, FutureMethod::Wake.as_str()),
                values.map(|waker| self.js.call(self.runtime(RuntimeValue::Deref), [waker])),
            ),
            FutureFunction::WakerWakeOwned => self.js.call(
                self.runtime_member(RuntimeValue::Waker, FutureMethod::WakeOwned.as_str()),
                values,
            ),
            FutureFunction::RawWakerNew => self.js.call(
                self.runtime_member(RuntimeValue::RawWaker, FutureMethod::Of.as_str()),
                values,
            ),
            FutureFunction::RawWakerVTableNew => self.js.call(
                self.runtime_member(
                    RuntimeValue::RawWakerVTable,
                    FutureMethod::Promoted.as_str(),
                ),
                values,
            ),
            FutureFunction::RawWakerVTableOfStatic => self.js.call(
                self.runtime_member(
                    RuntimeValue::RawWakerVTable,
                    FutureMethod::OfStatic.as_str(),
                ),
                values,
            ),
            FutureFunction::WakerFromRaw => self.waker_call(FutureMethod::OfRaw, values),
            FutureFunction::WakerNew => self.waker_call(FutureMethod::OfParts, values),
            FutureFunction::WakerFromFunction => self.waker_call(FutureMethod::OfFunction, values),
            FutureFunction::WakerData => {
                self.waker_call(FutureMethod::Data, self.waker_reads(values))
            }
            FutureFunction::WakerVTable => {
                self.waker_call(FutureMethod::VTable, self.waker_reads(values))
            }
            FutureFunction::WakerWillWake => {
                self.waker_call(FutureMethod::WillWake, self.waker_reads(values))
            }
            // What the closure holds is dropped with the last waker that calls it.
            FutureFunction::WakerFn => {
                let glue = arguments
                    .first()
                    .and_then(|value| self.drop_function(&value.ty));
                self.js.call(
                    self.runtime_member(RuntimeValue::Waker, FutureMethod::Calling.as_str()),
                    values.chain(glue),
                )
            }
            FutureFunction::ThreadYield => self.js.undefined(),
            // What it holds is dropped with it when it is dropped unpolled.
            FutureFunction::Ready => {
                let glue = arguments
                    .first()
                    .and_then(|value| self.drop_function(&value.ty));
                self.js.call(
                    self.runtime_member(RuntimeValue::Future, FutureMethod::Ready.as_str()),
                    values.chain(glue),
                )
            }
            FutureFunction::PollMap => js.call(
                self.runtime_member(RuntimeValue::Poll, PollMethod::Map.as_str()),
                values,
            ),
            mapping @ (FutureFunction::PollMapOk | FutureFunction::PollMapErr) => {
                // A `Poll` of an `Option` of a `Result` has methods of the same names.
                let optional = arguments.first().is_some_and(|polled| {
                    matches!(
                        polled.ty.peel_references(),
                        Type::Std(StdType::Poll, held)
                            if matches!(held.first(), Some(Type::Std(StdType::Option, _)))
                    )
                });
                let method = match (mapping == FutureFunction::PollMapOk, optional) {
                    (true, false) => PollMethod::MapOk,
                    (true, true) => PollMethod::MapOkOption,
                    (false, false) => PollMethod::MapErr,
                    (false, true) => PollMethod::MapErrOption,
                };
                js.call(
                    self.runtime_member(RuntimeValue::Poll, method.as_str()),
                    values,
                )
            }
            tested @ (FutureFunction::PollIsReady | FutureFunction::PollIsPending) => {
                let Some(polled) = values.next() else {
                    return self.rejected(span, "rydshift: a poll test without its value");
                };
                let variant = if tested == FutureFunction::PollIsReady {
                    TaggedVariant::PollReady
                } else {
                    TaggedVariant::PollPending
                };
                js.binary(
                    js.member(
                        js.call(self.runtime(RuntimeValue::Deref), [polled]),
                        AdtField::Tag.as_str(),
                    ),
                    BinaryOperator::StrictEquality,
                    js.string(variant.tag()),
                )
            }
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `method` of the runtime's contexts, of the context the first of `values` refers to.
    fn context_call(
        &self,
        method: FutureMethod,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(context) = values.next() else {
            return self.rejected(span, "rydshift: a context's method without a context");
        };
        let context = self.js.call(self.runtime(RuntimeValue::Deref), [context]);
        self.js.call(
            self.runtime_member(RuntimeValue::Context, method.as_str()),
            std::iter::once(context).chain(values),
        )
    }

    /// `method` of the runtime's context builders.
    fn builder_call(
        &self,
        method: FutureMethod,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::ContextBuilder, method.as_str()),
            values,
        )
    }
}
