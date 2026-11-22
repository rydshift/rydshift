//! Formatting and printing: `format_args!` templates and the calls around them.

mod borrowed_buf;
mod c_strs;
mod calls;
mod discards;
mod env;
mod fs;
mod futures;
mod helpers;
mod io;
mod io_buffered;
mod iterator_debug;
mod library_calls;
mod operators;
mod option_deref;
mod option_result;
mod paired;
mod panics;
mod paths;
mod ranges;
mod records;
mod released;
mod template;

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{CallItem, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::located::{Reached, reached};
use rydshift_ir::std_item::atomic::{AtomicFunction, AtomicMethod};
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::std_item::duration::DurationFunction;
use rydshift_ir::std_item::hint::HintFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::ownership::Drops;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::IteratorsSite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use super::TsCodegen;
use super::calls::handed_glue::hands_drop_glue;
use super::calls::records::conversions::{blanket_into, cast_scalar};
use super::calls::shunted::shunted;
use super::calls::string::StringCall;
use super::expressions::comparisons::ComparisonCall;
use super::runtime::RuntimeValue;
use super::runtime::dynamic::DynField;
use super::runtime::library::net_namespace;
use super::runtime::methods::DurationMethod;
use super::runtime::methods::member_case;
use super::runtime::scalars::CharMethod;
use super::runtime::trait_records::TraitMethod;
use super::untranslated::Untranslated;
use helpers::wrapper_method;

/// A call of a standard item: the item, the proof of each bound it is called with, and the
/// layouts of what it sorts.
#[derive(Clone, Copy)]
pub struct StdCall<'c> {
    pub item: StdItem,
    pub impls: &'c [Proof],
    pub layouts: Option<LayoutSite>,
    /// The location the call hands what it calls that may panic, where Rust hands one.
    pub caller: Option<CallerLocation>,
    /// The location the call would hand a callee that tracks its caller, which a record of a
    /// bound is handed whichever impl meets it.
    pub site: Option<CallerLocation>,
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
        if drops_glue
            && !hands_drop_glue(item)
            && !shunted_sum
            && let Some(result) = self.discarding_call(call, arguments, output, span)
        {
            return result;
        }
        let mut values = self.operands(arguments);
        let released = self.released_closures(item, arguments, output, &mut values);
        let receiver_ty = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references());
        let on_fat_pointer =
            receiver_ty.is_some_and(|ty| self.fat_tail(ty).is_some()) && wrapper_method(item);
        if !on_fat_pointer {
            let made = self.std_call_with(call, arguments, output, span, values);
            return self.closures_released(made, &released, output);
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
                // A `&mut` of the pair may be a reference object to the place that holds it,
                // which a write through it replaces whole: the pair is what that holds.
                let (value, held_ty) = if let Type::Reference {
                    mutable: true,
                    pointee,
                } = &argument.ty
                {
                    (
                        js.call(self.runtime(RuntimeValue::Deref), [value]),
                        pointee.as_ref(),
                    )
                } else {
                    (value, &argument.ty)
                };
                let name = self.spill("fat", value, held_ty);
                vtable.get_or_insert_with(|| name.clone());
                js.member(js.ident(&name), DynField::Data.as_str())
            })
            .collect();
        let outer = self.erase_dyn.replace(true);
        let made = self.std_call_with(call, arguments, output, span, values);
        let result = self.closures_released(made, &released, output);
        self.erase_dyn.set(outer);
        match vtable {
            Some(holder) => self.paired_fat(result, output, &holder),
            None => result,
        }
    }

    /// `item` called on operand values that are already computed. A function Rust tracks the
    /// caller of is handed the location last in the runtime call its family made, where the
    /// family did not hand it.
    pub(crate) fn std_call_with(
        &self,
        call: StdCall<'_>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let (item, caller) = (call.item, self.std_call_caller(&call, arguments));
        self.caller_consumed.set(false);
        let made = self.std_family_call(call, arguments, output, span, values);
        // The location is this call's, handed here or by the family, whichever call it is part of.
        let consumed = self.caller_consumed.replace(true);
        match (reached(&CallItem::Std(item)), caller) {
            (Reached::Function, Some(caller)) if !consumed => {
                self.hand_runtime_caller(made, caller, span)
            }
            (Reached::Function | Reached::Located | Reached::Unlocated, _) => made,
        }
    }

    /// The location a standard function is handed: what Rust hands it, and for `count` and
    /// `last`, which an infinite iterator panics in, where they are called through a bound, or
    /// where a box's `last` calls the boxed iterator's.
    fn std_call_caller(
        &self,
        call: &StdCall<'_>,
        arguments: &[&Expression],
    ) -> Option<CallerLocation> {
        let StdItem::Iter(function @ (IterFunction::Count | IterFunction::Last)) = call.item else {
            return call.caller;
        };
        let boxed = arguments
            .first()
            .is_some_and(|receiver| matches!(receiver.ty, Type::Std(StdType::Box, _)));
        if boxed && function == IterFunction::Last {
            return Some(CallerLocation::Std(StdPanicSite::Iterators(
                IteratorsSite::BoxLastSource,
            )));
        }
        call.caller.or(call.site)
    }

    fn std_family_call(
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
            site,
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
            StdItem::Once(function) => {
                self.once_call(function, arguments, output, values.collect(), span)
            }
            StdItem::SliceRuns(function) => {
                self.slice_runs(function, arguments, values.collect(), output, span)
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
                    site,
                };
                self.collection_call(function, call, arguments, output, span, values)
            }
            StdItem::Path(function) => {
                self.path_call(function, impls, arguments, output, values.collect(), span)
            }
            StdItem::CStr(function) => {
                self.c_str_call(function, impls, arguments, values.collect(), span)
            }
            StdItem::Env(function) => {
                self.env_call(function, impls, arguments, output, values.collect(), span)
            }
            StdItem::Fs(function) => {
                self.fs_call(function, impls, arguments, output, values.collect(), span)
            }
            StdItem::Net(function) => self.js.call(
                self.runtime_member(net_namespace(function.of()), function.runtime_name()),
                values,
            ),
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
            StdItem::Future(function) => self.future_call(function, call, arguments, values, span),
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
            StdItem::Hint(HintFunction::SpinLoop) => js.undefined(),
            StdItem::Panic(function) => self.panic_std_call(function, impls, values, caller, span),
            StdItem::Clone(CloneFunction::Clone) => {
                let location = impls
                    .first()
                    .and_then(|proof| self.record_caller(proof, caller, site));
                self.clone_call(impls, arguments, location, span, values)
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
            StdItem::Cmp(function) => self.comparison_std_call(
                function,
                ComparisonCall {
                    impls,
                    caller,
                    site,
                },
                arguments,
                values,
                span,
            ),
            StdItem::String(function) => {
                let call = StringCall { impls, caller };
                self.string_call(function, call, arguments, output, span, values)
            }
            StdItem::Vec(function) => {
                self.vec_call(function, impls, layouts, arguments, values, span)
            }
            StdItem::Iter(function) => {
                self.iter_call(function, call, arguments, output, span, values)
            }
            StdItem::Io(function) => self.io_call(function, impls, arguments, values, span),
            StdItem::Layout(function) => {
                self.layout_call(function, layouts, arguments, span, values)
            }
            // A value no code reads before it writes it, held as any value of its type is.
            StdItem::Mem(MemFunction::MaybeUninitUninit) => JsExpression::new_ts_as_expression(
                SPAN,
                JsExpression::new_ts_as_expression(
                    SPAN,
                    self.js.undefined(),
                    self.js.ty_unknown(),
                    &self.js,
                ),
                self.compile_type(output),
                &self.js,
            ),
            StdItem::Mem(function) => {
                self.memory_call(function, impls, layouts, arguments, span, values)
            }
            StdItem::Thread(function) => self.thread_call(function, impls, arguments, values, span),
            StdItem::Sync(function) => {
                self.reject_untranslated(Untranslated::of_sync(function), span)
            }
            StdItem::Atomic(function) => self.atomic_call(function, arguments, values.collect()),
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
                } else if matches!(output.peel_references(), Type::Std(StdType::Atomic, _)) {
                    self.atomic_call(
                        AtomicFunction::Method(AtomicMethod::New),
                        arguments,
                        vec![value],
                    )
                } else {
                    self.converted(value, &argument.ty, output, impls, layouts, span)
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
                // The impl of every type by its `Into`, where no cast of a scalar makes it.
                if !cast_scalar(&argument.ty)
                    && let Some(into) = impls.iter().find_map(blanket_into)
                {
                    return self
                        .tried_by_into(into, value, span)
                        .unwrap_or_else(|| self.js.undefined());
                }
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
            StdItem::Ops(function) => {
                self.ops_call(function, call, arguments, output, values, span)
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
            // Of the flow a short-circuiting fold an impl writes its own of steps with: what goes
            // on, what stops, and the `ControlFlow` of either.
            StdItem::OptionResult(
                function @ (OptionResultFunction::TryFromOutput
                | OptionResultFunction::TryBranch
                | OptionResultFunction::TryFromResidual),
            ) => {
                let (made, recorded) = if function == OptionResultFunction::TryFromOutput {
                    (RuntimeValue::Proceed, "fromOutput")
                } else if function == OptionResultFunction::TryFromResidual {
                    (RuntimeValue::Stop, "fromResidual")
                } else {
                    (RuntimeValue::Branched, "branch")
                };
                // Elsewhere the same of the impl of `Try`, or of `FromResidual`, the proof
                // selects.
                let record = match impls.first() {
                    Some(proof) => match self.trait_record(proof, span) {
                        Some(record) => Some(record),
                        None => return self.rejected(span, "rydshift: a `Try` without its record"),
                    },
                    None => None,
                };
                match values.next() {
                    Some(value) if values.next().is_none() => match record {
                        Some(record) => self.js.call(self.js.member(record, recorded), [value]),
                        None => self.js.call(self.runtime(made), [value]),
                    },
                    Some(_) | None => self.rejected(
                        span,
                        "rydshift: an operation of a fold's flow without one value",
                    ),
                }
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
