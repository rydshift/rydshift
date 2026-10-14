//! Formatting and printing: `format_args!` templates and the calls around them.

mod calls;
mod discards;
mod helpers;
mod option_result;
mod ranges;
mod records;

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};

use super::TsCodegen;
use super::calls::collection_methods::hands_drop_glue;
use super::runtime::dynamic::DynField;
use super::runtime::library::library_member;
use super::runtime::methods::member_case;
use super::runtime::ordering::TraitMethod;
use super::runtime::process::ProcessMethod;
use super::runtime::vec::VecMethod;
use super::runtime::{
    CharMethod, DurationMethod, FmtMethod, FutureMethod, RuntimeValue, StrMethod,
};
use super::types::dynamic::{dyn_tail, fat_tail};
use crate::ir::call::{Proof, ProofSource, TraitId};
use crate::ir::expression::Expression;
use crate::ir::operator::BinaryOp;
use crate::ir::std_item::clone::CloneFunction;
use crate::ir::std_item::duration::DurationFunction;
use crate::ir::std_item::future::FutureFunction;
use crate::ir::std_item::hint::HintFunction;
use crate::ir::std_item::num::NumFunction;
use crate::ir::std_item::ops::OpsFunction;
use crate::ir::std_item::ownership::Drops;
use crate::ir::std_item::panic::PanicFunction;
use crate::ir::std_item::range::RangeFunction;
use crate::ir::std_item::{StdItem, StdTrait, StdType};
use crate::ir::symbol::SpanId;
use crate::ir::types::{IntType, Type};
use helpers::wrapper_method;

impl<'a> TsCodegen<'_, 'a> {
    pub fn std_call(
        &self,
        item: StdItem,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // A function that can drop a value it is given is generated for values with drop glue
        // only where the runtime is handed that glue.
        let receiver = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references());
        let drops_glue = match item.drops() {
            Drops::Nothing => false,
            Drops::Anything => {
                self.carries_drop_glue(output)
                    || arguments
                        .iter()
                        .any(|argument| self.carries_drop_glue(&argument.ty))
            }
            Drops::Argument(position) => arguments
                .get(position)
                .is_some_and(|argument| self.needs_drop(&argument.ty)),
            Drops::ReceiverPart(part) => matches!(
                receiver,
                Some(Type::Std(StdType::Option | StdType::Result, parts))
                    if parts.get(part).is_some_and(|part| self.needs_drop(part))
            ),
            // An iterator that does not say what it yields is judged by what it holds.
            Drops::Items => match receiver.and_then(Type::iterator_item) {
                Some(item) => self.needs_drop(item),
                None => receiver.is_some_and(|receiver| self.needs_drop(receiver)),
            },
        };
        if drops_glue && !hands_drop_glue(item) {
            if let Some(result) = self.discarding_call(item, impls, arguments, output, span) {
                return result;
            }
            return self.rejected(
                span,
                format!(
                    "rydshift: `{item:?}` can drop a value with drop glue inside the standard library, and that is not generated yet"
                ),
            );
        }
        let values = self.operands(arguments);
        let receiver_ty = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references());
        let on_fat_pointer =
            receiver_ty.is_some_and(|ty| fat_tail(ty).is_some()) && wrapper_method(item);
        if !on_fat_pointer {
            return self.std_call_with(item, impls, arguments, output, span, values);
        }
        // A method of a fat pointer works on the wrapper it holds. What comes back still
        // points to the trait object, so it takes the vtable along.
        let mut vtable = None;
        let values = values
            .into_iter()
            .zip(arguments)
            .map(|(value, argument)| {
                if Some(argument.ty.peel_references()) != receiver_ty {
                    return value;
                }
                let name = self.spill("fat", value, &argument.ty);
                vtable.get_or_insert_with(|| name.clone());
                js.member(js.ident(&name), DynField::Data.as_str())
            })
            .collect();
        let outer = self.erase_dyn.replace(true);
        let result = self.std_call_with(item, impls, arguments, output, span, values);
        self.erase_dyn.set(outer);
        match (dyn_tail(output), vtable) {
            (Some(_), Some(holder)) => js.object([
                (DynField::Data.as_str().to_string(), result),
                (
                    DynField::Vtable.as_str().to_string(),
                    js.member(js.ident(&holder), DynField::Vtable.as_str()),
                ),
            ]),
            (None, _) | (_, None) => result,
        }
    }

    /// `item` called on operand values that are already computed.
    fn std_call_with(
        &self,
        item: StdItem,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let mut values = values.into_iter();
        match item {
            StdItem::Cell(function) => {
                self.cell_call(function, impls, arguments, output, values, span)
            }
            StdItem::CollectionMethod(call) => {
                self.collection_method(call, impls, arguments, values.collect(), span)
            }
            StdItem::Web(function) => self.web_call(function, values.collect()),
            StdItem::Library(function) => {
                let (namespace, member) = library_member(function);
                let mut operands: Vec<_> = values.collect();
                for proof in impls {
                    let Some(record) = self.trait_record(proof, span) else {
                        return js.undefined();
                    };
                    operands.push(record);
                }
                js.call(self.runtime_member(namespace, member), operands)
            }
            StdItem::Collection(function) => {
                self.collection_call(function, impls, output, span, values)
            }
            StdItem::Duration(function) => {
                let method = match function {
                    DurationFunction::FromSecs => DurationMethod::FromSecs,
                    DurationFunction::FromMillis => DurationMethod::FromMillis,
                    DurationFunction::AsSecs => DurationMethod::AsSecs,
                    DurationFunction::SubsecMillis => DurationMethod::SubsecMillis,
                    DurationFunction::AsMillis => DurationMethod::AsMillis,
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Duration, method.as_str()),
                    values,
                )
            }
            StdItem::Future(FutureFunction::IntoFuture) => match values.next() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: IntoFuture::into_future without a value"),
            },
            StdItem::Future(FutureFunction::Poll)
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
            StdItem::Future(FutureFunction::Poll) => {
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
            StdItem::Future(FutureFunction::PinNewUnchecked | FutureFunction::GetContext) => {
                match values.next_back() {
                    Some(value) => value,
                    None => self.rejected(
                        span,
                        "rydshift: transparent future operation without a value",
                    ),
                }
            }
            StdItem::Future(FutureFunction::BoxPin | FutureFunction::PinAsMut) => {
                match values.next_back() {
                    Some(value) => value,
                    None => {
                        self.rejected(span, "rydshift: transparent pin operation without a value")
                    }
                }
            }
            StdItem::Future(FutureFunction::WakerNoop) => self.js.call(
                self.runtime_member(RuntimeValue::Waker, FutureMethod::Noop.as_str()),
                [],
            ),
            StdItem::Future(FutureFunction::ContextFromWaker) => self.js.call(
                self.runtime_member(RuntimeValue::Context, FutureMethod::FromWaker.as_str()),
                values,
            ),
            StdItem::Future(FutureFunction::ContextWaker) => values.next().map_or_else(
                || self.rejected(span, "rydshift: Context::waker without a context"),
                |context| {
                    let context = self.js.call(self.runtime(RuntimeValue::Deref), [context]);
                    self.js.member(context, FutureMethod::Waker.as_str())
                },
            ),
            StdItem::Future(FutureFunction::WakerWake) => self.js.call(
                self.runtime_member(RuntimeValue::Waker, FutureMethod::Wake.as_str()),
                values.map(|waker| self.js.call(self.runtime(RuntimeValue::Deref), [waker])),
            ),
            StdItem::Future(FutureFunction::ThreadYield) => self.js.undefined(),
            StdItem::Char(function) => {
                let method = CharMethod::of(function);
                js.call(
                    self.runtime_member(RuntimeValue::Char, method.as_str()),
                    values,
                )
            }
            StdItem::Hint(HintFunction::BlackBox) => match values.next() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: black_box without a value"),
            },
            StdItem::Panic(PanicFunction::Format) => match values.next() {
                Some(arguments) => {
                    let message = js.call(self.runtime(RuntimeValue::Format), [arguments]);
                    js.call(self.runtime(RuntimeValue::Panic), [message])
                }
                None => self.rejected(span, "rydshift: formatted panic without arguments"),
            },
            StdItem::Panic(PanicFunction::Message) => {
                js.call(self.runtime(RuntimeValue::Panic), values)
            }
            StdItem::Panic(PanicFunction::AssertFailed) => {
                let mut arguments: Vec<_> = values.collect();
                for implementation in impls.iter().take(2) {
                    let Some(record) = self.fmt_record_for_bound(implementation, span) else {
                        return self
                            .rejected(span, "rydshift: assert failure without its Debug impl");
                    };
                    arguments.push(record);
                }
                self.fmt_call(FmtMethod::AssertFailed, arguments)
            }
            StdItem::Panic(PanicFunction::Exit) => self.js.call(
                self.runtime_member(RuntimeValue::Io, ProcessMethod::Exit.as_str()),
                values,
            ),
            StdItem::Panic(PanicFunction::Unreachable) => self.js.call(
                self.runtime(RuntimeValue::Panic),
                [self.js.string("internal error: entered unreachable code")],
            ),
            StdItem::Panic(PanicFunction::Explicit) => self.js.call(
                self.runtime(RuntimeValue::Panic),
                [self.js.string("explicit panic")],
            ),
            StdItem::Panic(
                function @ (PanicFunction::Display | PanicFunction::UnreachableDisplay),
            ) => {
                let (Some(value), Some(formatter)) = (
                    values.next(),
                    impls
                        .first()
                        .and_then(|bound| self.fmt_formatter(bound, span)),
                ) else {
                    return self.rejected(span, "rydshift: a displayed panic without its value");
                };
                let shown = self.fmt_call(FmtMethod::Display, vec![value, formatter]);
                let message = if function == PanicFunction::UnreachableDisplay {
                    js.binary(
                        js.string("internal error: entered unreachable code: "),
                        BinaryOperator::Addition,
                        shown,
                    )
                } else {
                    shown
                };
                js.call(self.runtime(RuntimeValue::Panic), [message])
            }
            StdItem::Clone(CloneFunction::Clone) => {
                self.clone_call(impls, arguments, output, span, values)
            }
            StdItem::Clone(CloneFunction::CloneFrom) => {
                self.clone_from_call(impls, arguments, values, span)
            }
            StdItem::Clone(CloneFunction::Default) => {
                let Some(record) = impls
                    .first()
                    .and_then(|bound| self.trait_record(bound, span))
                else {
                    return self.rejected(span, "rydshift: Default without its selected impl");
                };
                js.call(js.member(record, TraitMethod::Default.as_str()), [])
            }
            StdItem::Cmp(function) => {
                self.comparison_std_call(function, impls, arguments, values, span)
            }
            StdItem::String(function) => {
                self.string_call(function, impls, arguments, output, span, values)
            }
            StdItem::Vec(function) => self.vec_call(function, impls, arguments, values, span),
            StdItem::Iter(function) => {
                self.iter_call(function, impls, arguments, output, span, values)
            }
            StdItem::Mem(function) => self.memory_call(function, impls, arguments, span, values),
            StdItem::Num(NumFunction::From) => {
                let (Some(argument), Some(value)) = (arguments.first(), values.next()) else {
                    return self.rejected(span, "rydshift: From conversion without an argument");
                };
                if matches!(output.peel_references(), Type::Parameter(_)) {
                    let Some(record) = impls
                        .iter()
                        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::From))
                        .and_then(|proof| self.trait_record(proof, span))
                    else {
                        return self.rejected(span, "rydshift: From parameter has no proof");
                    };
                    self.js
                        .call(self.js.member(record, TraitMethod::From.as_str()), [value])
                } else {
                    self.converted(value, &argument.ty, output, span)
                }
            }
            StdItem::Num(NumFunction::TryFrom | NumFunction::TryInto) => {
                let (Some(argument), Some(value)) = (arguments.first(), values.next()) else {
                    return self.rejected(span, "rydshift: TryFrom conversion without an argument");
                };
                let Type::Std(StdType::Result, result_arguments) = output.peel_references() else {
                    return self.rejected(span, "rydshift: TryFrom result is not a Result");
                };
                let Some(target) = result_arguments.first() else {
                    return self.rejected(span, "rydshift: TryFrom result has no success type");
                };
                self.try_cast(value, &argument.ty, target, span)
            }
            StdItem::Num(NumFunction::Method(numeric, method)) => {
                self.js.call(self.numeric_member(numeric, method), values)
            }
            StdItem::Num(NumFunction::Ascii(method)) => self.js.call(
                self.runtime_member(RuntimeValue::Ascii, &member_case(method.name())),
                values,
            ),
            StdItem::Ops(OpsFunction::Index) => {
                let method = match arguments.get(1).map(|index| index.ty.peel_references()) {
                    Some(Type::Int(IntType::Usize)) => VecMethod::Index,
                    Some(_) => VecMethod::IndexRange,
                    None => return self.rejected(span, "rydshift: indexing without an index type"),
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Vec, method.as_str()),
                    values,
                )
            }
            StdItem::Ops(OpsFunction::IndexMut) => {
                let method = if let Type::Reference { pointee, .. } = output
                    && matches!(pointee.peel_references(), Type::Slice(_))
                {
                    VecMethod::IndexMutRange
                } else if let Type::Reference { pointee, .. } = output
                    && super::types::boxed_mutable_reference(pointee, self.index)
                {
                    VecMethod::IndexMut
                } else {
                    VecMethod::Index
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Vec, method.as_str()),
                    values,
                )
            }
            StdItem::Ops(OpsFunction::Assign(op)) => {
                self.compound_assign_call(op, impls, arguments, values, span)
            }
            StdItem::Ops(OpsFunction::Unary(op)) => match (values.next(), arguments.first()) {
                (Some(value), Some(operand)) => {
                    let operand_ty = operand.ty.peel_references();
                    // A number or a bool is computed in place; any other type has a record.
                    if matches!(operand_ty, Type::Int(_) | Type::Float(_) | Type::Bool) {
                        return self.unary(op, value, operand_ty, span);
                    }
                    let Some(record) = impls
                        .first()
                        .and_then(|proof| self.trait_record(proof, span))
                    else {
                        return self.rejected(span, "rydshift: operator call without its record");
                    };
                    js.call(
                        js.member(record, TraitMethod::of_unary(op).as_str()),
                        [value],
                    )
                }
                (None, _) | (_, None) => {
                    self.rejected(span, "rydshift: operator call without its operand")
                }
            },
            StdItem::Ops(OpsFunction::DerefMut) => match values.next() {
                Some(value) => self.deref_mut(arguments.first().copied(), value, output),
                None => self.rejected(span, "rydshift: mutable dereference without a value"),
            },
            StdItem::Ops(OpsFunction::AsRef) => match values.next() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: as_ref without a value"),
            },
            StdItem::Ops(OpsFunction::Binary(op)) => {
                let (Some(left), Some(right), Some(operand)) =
                    (values.next(), values.next(), arguments.first())
                else {
                    return self.rejected(span, "rydshift: arithmetic call without two operands");
                };
                let operand_ty = operand.ty.peel_references();
                // A number or a bool is computed in place; any other type has a record.
                if matches!(operand_ty, Type::Int(_) | Type::Float(_) | Type::Bool) {
                    return self.binary(op, left, right, operand_ty, None, span);
                }
                // `String + &str` is the text with the other appended.
                if op == BinaryOp::Add && matches!(operand_ty, Type::Std(StdType::String, _)) {
                    return js.call(
                        self.runtime_member(RuntimeValue::Str, StrMethod::PushStr.as_str()),
                        [left, right],
                    );
                }
                let Some(record) = impls
                    .first()
                    .and_then(|proof| self.trait_record(proof, span))
                else {
                    return self.rejected(span, "rydshift: operator call without its record");
                };
                let Some(method) = TraitMethod::of_binary(op) else {
                    return self.rejected(span, "rydshift: this is not an operator trait");
                };
                js.call(js.member(record, method.as_str()), [left, right])
            }
            StdItem::Range(RangeFunction::Inclusive) => self.inclusive_range(arguments, values),
            StdItem::Range(RangeFunction::From) => self.range_from(arguments, values, span),
            StdItem::Range(RangeFunction::To) => self.range_to(values),
            StdItem::Range(RangeFunction::ToInclusive) => self.range_to_inclusive(values),
            StdItem::Range(RangeFunction::Contains(kind) | RangeFunction::IsEmpty(kind)) => {
                self.range_bound(item, kind, impls, values, span)
            }
            StdItem::Range(
                RangeFunction::Start | RangeFunction::End | RangeFunction::IntoInner,
            ) => self.range_edge(item, values, span),
            StdItem::Slice(function) => self.slice_call(function, impls, arguments, values, span),
            StdItem::OptionResult(function) => {
                self.option_result_std_call(function, impls, arguments, output, span, values)
            }
            StdItem::Fmt(function) => {
                self.format_std_call(function, impls, arguments, span, values)
            }
        }
    }
}
