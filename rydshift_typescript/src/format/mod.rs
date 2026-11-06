//! Formatting and printing: `format_args!` templates and the calls around them.

mod calls;
mod discards;
mod futures;
mod helpers;
mod iterator_debug;
mod library_calls;
mod option_result;
mod ranges;
mod records;
mod template;

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::std_item::duration::DurationFunction;
use rydshift_ir::std_item::hint::HintFunction;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_item::ownership::Drops;
use rydshift_ir::std_item::panic::PanicFunction;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::std_item::{StdItem, StdTrait, StdType};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{IntType, Type};

use super::TsCodegen;
use super::calls::collection_methods::hands_drop_glue;
use super::calls::shunted::shunted;
use super::runtime::dynamic::DynField;
use super::runtime::fmt::FmtMethod;
use super::runtime::methods::member_case;
use super::runtime::ordering::TraitMethod;
use super::runtime::process::ProcessMethod;
use super::runtime::vec::VecMethod;
use super::runtime::{CharMethod, DurationMethod, RuntimeValue, StrMethod};
use super::untranslated::Untranslated;
use helpers::wrapper_method;

/// A call of a standard item: the item, the proof of each bound it is called with, and the
/// layouts of what it sorts.
#[derive(Clone, Copy)]
pub struct StdCall<'c> {
    pub item: StdItem,
    pub impls: &'c [Proof],
    pub layouts: Option<LayoutSite>,
    /// The location the call hands what it calls that may panic, where it hands one.
    pub caller: Option<CallerLocation>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub fn std_call(
        &self,
        call: StdCall<'_>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let item = call.item;
        if let Some(family) = Untranslated::of_item(item) {
            return self.reject_untranslated(family, span);
        }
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
        // A shunted sum drops what the iterator still holds by the iterator's own glue, and its
        // total by the glue it is handed.
        let shunted_sum = matches!(
            item,
            StdItem::Iter(IterFunction::Sum | IterFunction::Product)
        ) && shunted(output);
        if drops_glue && !hands_drop_glue(item) && !shunted_sum {
            if let Some(result) = self.discarding_call(call, arguments, output, span) {
                return result;
            }
            return self.rejected(
                span,
                "rydshift: this call can drop a value with drop glue inside the standard library, and that is not generated yet",
            );
        }
        let values = self.operands(arguments);
        let receiver_ty = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references());
        let on_fat_pointer =
            receiver_ty.is_some_and(|ty| self.fat_tail(ty).is_some()) && wrapper_method(item);
        if !on_fat_pointer {
            return self.std_call_with(call, arguments, output, span, values);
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
        let result = self.std_call_with(call, arguments, output, span, values);
        self.erase_dyn.set(outer);
        match (self.dyn_tail(output), vtable) {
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
    pub(crate) fn std_call_with(
        &self,
        call: StdCall<'_>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let StdCall {
            item,
            impls,
            layouts,
            caller,
        } = call;
        let js = &self.js;
        let mut values = values.into_iter();
        match item {
            StdItem::Any(function) => self.any_call(function, impls, arguments, values, span),
            StdItem::Cell(function) => {
                self.cell_call(function, impls, arguments, output, values, span)
            }
            StdItem::CollectionMethod(call) => {
                self.collection_method(call, impls, layouts, arguments, values.collect(), span)
            }
            StdItem::Library(LibraryFunction::ArrayFromFn) => {
                self.array_from_fn(values.collect(), output, span)
            }
            StdItem::Library(function) => {
                self.library_call(item, function, impls, arguments, values, span)
            }
            StdItem::Collection(function) => {
                let call = StdCall {
                    item,
                    impls,
                    layouts,
                    caller,
                };
                self.collection_call(function, call, arguments, output, span, values)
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
            StdItem::Future(function) => self.future_call(function, impls, arguments, values, span),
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
                Some(arguments) => js.call(
                    self.runtime(RuntimeValue::PanicArguments),
                    std::iter::once(arguments).chain(self.handed_caller(caller, span)),
                ),
                None => self.rejected(span, "rydshift: formatted panic without arguments"),
            },
            StdItem::Panic(PanicFunction::Message) => match values.next() {
                Some(message) => self.literal_panic(message, self.handed_caller(caller, span)),
                None => self.rejected(span, "rydshift: a panic without its message"),
            },
            StdItem::Panic(PanicFunction::AssertFailed) => {
                let mut arguments: Vec<_> = values.collect();
                for implementation in impls.iter().take(2) {
                    let Some(record) = self.fmt_record_for_bound(implementation, span) else {
                        return self
                            .rejected(span, "rydshift: assert failure without its Debug impl");
                    };
                    arguments.push(record);
                }
                arguments.extend(self.handed_caller(caller, span));
                self.fmt_call(FmtMethod::AssertFailed, arguments)
            }
            StdItem::Panic(PanicFunction::Exit) => self.js.call(
                self.runtime_member(RuntimeValue::Io, ProcessMethod::Exit.as_str()),
                values,
            ),
            StdItem::Panic(PanicFunction::Abort) => self.js.call(
                self.runtime_member(RuntimeValue::Io, ProcessMethod::Abort.as_str()),
                values,
            ),
            StdItem::Panic(PanicFunction::Unreachable) => self.literal_panic(
                self.js.string("internal error: entered unreachable code"),
                self.handed_caller(caller, span),
            ),
            StdItem::Panic(PanicFunction::Explicit) => self.literal_panic(
                self.js.string("explicit panic"),
                self.handed_caller(caller, span),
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
                let shown = self.fmt_call(FmtMethod::Render, vec![value, formatter]);
                let message = if function == PanicFunction::UnreachableDisplay {
                    js.binary(
                        js.string("internal error: entered unreachable code: "),
                        BinaryOperator::Addition,
                        shown,
                    )
                } else {
                    shown
                };
                self.formatted_panic(message, self.handed_caller(caller, span))
            }
            StdItem::Clone(CloneFunction::Clone) => self.clone_call(impls, arguments, span, values),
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
            StdItem::Vec(function) => {
                self.vec_call(function, impls, layouts, arguments, values, span)
            }
            StdItem::Iter(function) => {
                self.iter_call(function, impls, arguments, output, span, values)
            }
            StdItem::Mem(function) => self.memory_call(function, impls, arguments, span, values),
            StdItem::Thread(function) => self.thread_call(function, impls, arguments, values, span),
            StdItem::Sync(function) => {
                self.reject_untranslated(Untranslated::of_sync(function), span)
            }
            StdItem::Atomic(_) => self.reject_untranslated(Untranslated::Atomics, span),
            StdItem::Unwind(function) => {
                self.unwind_call(function, impls, arguments, values, caller, span)
            }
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
            StdItem::Num(NumFunction::Method(numeric, method)) => self
                .js
                .call(self.numeric_member(numeric, method, span), values),
            StdItem::Num(NumFunction::Ascii(method)) => self.js.call(
                self.runtime_member(RuntimeValue::Ascii, &member_case(method.name())),
                values,
            ),
            StdItem::Num(NumFunction::NonZero(function)) => {
                self.non_zero_call(function, arguments, output, span, values)
            }
            StdItem::Ops(OpsFunction::Index) => {
                let method = match arguments.get(1).map(|index| index.ty.peel_references()) {
                    Some(Type::Int(IntType::Usize)) if self.unchecked() => {
                        VecMethod::IndexUnchecked
                    }
                    Some(Type::Int(IntType::Usize)) => VecMethod::Index,
                    Some(_) => VecMethod::IndexRange,
                    None => return self.rejected(span, "rydshift: indexing without an index type"),
                };
                self.js.call(
                    self.runtime_member(RuntimeValue::Vec, method.as_str()),
                    self.indexed_operands(values, arguments),
                )
            }
            StdItem::Ops(OpsFunction::IndexMut) => {
                match arguments
                    .first()
                    .and_then(|receiver| self.index_function(&receiver.ty, output))
                {
                    Some(function) => {
                        let operands = self.indexed_operands(values, arguments);
                        self.js.call(function, operands)
                    }
                    None => self.rejected(
                        span,
                        "rydshift: this impl of a standard trait is not generated",
                    ),
                }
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
            StdItem::Slice(function) => {
                self.slice_call(function, impls, layouts, arguments, values, span)
            }
            StdItem::OptionResult(function) => {
                self.option_result_std_call(function, impls, arguments, output, span, values)
            }
            StdItem::Fmt(function) => {
                self.format_std_call(function, impls, arguments, span, values)
            }
        }
    }
}
