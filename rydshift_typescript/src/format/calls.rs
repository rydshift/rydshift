//! Formatting calls dispatched from the standard-call entry point.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::places::{Keeping, formatted_guard, formatted_reference, read_again};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::fmt::{BuilderMethod, DebugBuilder, FmtFunction, Written};
use rydshift_ir::std_item::{StdType, StdType::Formatter};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::fmt::{FmtMethod, WriterMethod};
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::methods::StrMethod;
use super::super::runtime::methods::member_case;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, the argument `argument` a placeholder writes through `bound`: where it writes an
    /// addressed reference's address, the `Ref` that keeps it (`expressions/addressed.rs`), made
    /// again of the reference `format_args!` borrowed where reading it again is reading a place.
    fn pointer_argument(
        &self,
        value: JsExpression<'a>,
        bound: &Proof,
        argument: Option<&Expression>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let formatted = &bound.trait_ref.self_ty;
        if bound.trait_ref.trait_id != TraitId::Std(StdTrait::Fmt(FmtTrait::Pointer)) {
            return value;
        }
        let Type::Reference { pointee, .. } = formatted else {
            return value;
        };
        // `()` is held as no value, so nothing but the reference says where it lies.
        let unit = **pointee == Type::Unit;
        if !unit && !self.addressed_reference(formatted) {
            return value;
        }
        let reference = self
            .body
            .get()
            .zip(argument)
            .and_then(|(body, argument)| formatted_reference(body, argument));
        if let Some(reference) = reference
            && reference.ty == *formatted
        {
            if read_again(reference) {
                // The tuple's other readers read its value alone; this one reads its place.
                let unread = self.unread.take();
                let made = if unit {
                    self.reference_pointer(reference, None, span)
                } else {
                    self.compile_addressed(reference, Keeping::Elsewhere)
                };
                self.unread.replace(unread);
                return made;
            }
            if formatted_guard(reference) {
                return value;
            }
        }
        if unit {
            // What only a call gives of `()` lies where nothing else does, at its alignment.
            return self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "danglingCell"),
                [self.js.undefined(), self.js.bigint("1")],
            );
        }
        self.unplaced(pointee, span);
        value
    }

    pub(super) fn format_std_call(
        &self,
        function: FmtFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match function {
            FmtFunction::ArgumentsFromStr => {
                let pieces = js.array(values);
                self.fmt_call(FmtMethod::Compose, vec![pieces, js.array([]), js.array([])])
            }
            FmtFunction::ArgumentNew(_) => {
                let (Some(value), Some(bound)) = (values.next(), impls.first()) else {
                    return self.rejected(span, "rydshift: a formatted argument without its trait");
                };
                // A formatter that cannot be made is reported where it is made.
                let Some(formatter) = self.fmt_formatter(bound, span) else {
                    return js.undefined();
                };
                let value = self.pointer_argument(value, bound, arguments.first().copied(), span);
                self.fmt_call(FmtMethod::Arg, vec![value, formatter])
            }
            FmtFunction::ArgumentCount => self.fmt_call(FmtMethod::Count, values.collect()),
            FmtFunction::Format if self.holds_string_objects() => js.call(
                self.runtime_member(RuntimeValue::RustString, FmtMethod::Format.as_str()),
                values,
            ),
            FmtFunction::Format => js.call(self.runtime(RuntimeValue::Format), values),
            FmtFunction::Print => js.call(self.runtime(RuntimeValue::Print), values),
            FmtFunction::Eprint => js.call(self.runtime(RuntimeValue::Eprint), values),
            FmtFunction::MustUse => match values.next() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: must_use without a value"),
            },
            FmtFunction::ArgumentsAsStr => self.fmt_call(FmtMethod::AsStr, values.collect()),
            FmtFunction::Formatter(method) => {
                let Some(receiver) = values.next() else {
                    return self.rejected(span, "rydshift: a Formatter method without a receiver");
                };
                // A method of the formatter is a function of `Formatter` that takes it first.
                js.call(
                    self.runtime_member(RuntimeValue::Formatter, &member_case(method.name())),
                    std::iter::once(receiver).chain(values),
                )
            }
            FmtFunction::DebugStructFinish(fields) => {
                let (Some(formatter), Some(name)) = (values.next(), values.next()) else {
                    return self.rejected(span, "rydshift: derived struct formatter is incomplete");
                };
                let mut names = Vec::new();
                let mut field_values = Vec::new();
                for _ in 0..fields {
                    let (Some(field_name), Some(value)) = (values.next(), values.next()) else {
                        return self.rejected(span, "rydshift: malformed derived struct formatter");
                    };
                    names.push(field_name);
                    field_values.push(value);
                }
                let records: Option<Vec<_>> = impls
                    .iter()
                    .map(|proof| self.fmt_record_for_bound(proof, span))
                    .collect();
                let Some(records) = records else {
                    return self.rejected(
                        span,
                        "rydshift: derived struct formatter has no field record",
                    );
                };
                self.fmt_call(
                    FmtMethod::DebugStructFieldsFinish,
                    vec![
                        formatter,
                        name,
                        js.array(names),
                        js.array(field_values),
                        js.array(records),
                    ],
                )
            }
            FmtFunction::DebugTupleFinish(fields) => {
                let (Some(formatter), Some(name)) = (values.next(), values.next()) else {
                    return self.rejected(span, "rydshift: derived tuple formatter is incomplete");
                };
                let field_values: Vec<_> = values.take(fields.into()).collect();
                if field_values.len() != usize::from(fields) {
                    return self.rejected(span, "rydshift: malformed derived tuple formatter");
                }
                let records: Option<Vec<_>> = impls
                    .iter()
                    .map(|proof| self.fmt_record_for_bound(proof, span))
                    .collect();
                let Some(records) = records else {
                    return self.rejected(
                        span,
                        "rydshift: derived tuple formatter has no field record",
                    );
                };
                self.fmt_call(
                    FmtMethod::DebugTupleFieldsFinish,
                    vec![formatter, name, js.array(field_values), js.array(records)],
                )
            }
            FmtFunction::Builder(builder, method) => {
                let namespace = match builder {
                    DebugBuilder::Struct => RuntimeValue::DebugStruct,
                    DebugBuilder::Tuple => RuntimeValue::DebugTuple,
                    // A set is written as a list is, between braces.
                    DebugBuilder::List | DebugBuilder::Set => RuntimeValue::DebugList,
                    DebugBuilder::Map => RuntimeValue::DebugMap,
                };
                // What `entries` writes is handed the record of each of its parts.
                let records: Option<Vec<_>> = impls
                    .iter()
                    .map(|proof| self.fmt_record_for_bound(proof, span))
                    .collect();
                let Some(records) = records else {
                    return self.rejected(span, "rydshift: debug builder entries have no record");
                };
                let mut handed: Vec<JsExpression<'a>> = values.collect();
                // An array or a vector `entries` takes by value gives it each entry, which it
                // drops once written; what a panic leaves the iterator drops.
                let element = arguments
                    .get(1)
                    .filter(|_| method == BuilderMethod::Entries)
                    .and_then(|iterable| match &iterable.ty {
                        Type::Array { element, .. } => Some(element.as_ref()),
                        Type::Std(StdType::Vec, held) => held.first(),
                        _ => None,
                    });
                let glue = element.and_then(|element| self.drop_function(element));
                if let (Some(element), Some(slot)) =
                    (element.filter(|_| glue.is_some()), handed.get_mut(1))
                    && let Some(owned_glue) = self.drop_function(element)
                {
                    let iterable = std::mem::replace(slot, js.undefined());
                    *slot = js.call(
                        self.runtime_member(RuntimeValue::Iter, IteratorMethod::Owned.as_str()),
                        [iterable, owned_glue],
                    );
                }
                // A set's `entries` steps its iterator at a site of its own.
                let member = if builder == DebugBuilder::Set && method == BuilderMethod::Entries {
                    "setEntries".to_owned()
                } else {
                    member_case(method.name())
                };
                js.call(
                    self.runtime_member(namespace, &member),
                    handed.into_iter().chain(records).chain(glue),
                )
            }
            FmtFunction::Write(written) => {
                let (Some(receiver), Some(operand), Some(receiver_ir)) =
                    (values.next(), values.next(), arguments.first())
                else {
                    return self.rejected(span, "rydshift: a write without its operands");
                };
                if matches!(receiver_ir.ty.peel_references(), Type::Std(Formatter, _)) {
                    let method = match written {
                        Written::Arguments => WriterMethod::Arguments,
                        Written::Text => WriterMethod::Text,
                        Written::Char => WriterMethod::Char,
                    };
                    return js.call(
                        self.runtime_member(RuntimeValue::Formatter, method.as_str()),
                        [receiver, operand],
                    );
                }
                if !matches!(
                    receiver_ir.ty.peel_references(),
                    Type::Std(StdType::String, _)
                ) {
                    return self.rejected(span, "rydshift: unsupported formatting writer");
                }
                if written == Written::Arguments && self.holds_string_objects() {
                    return js.call(
                        self.runtime_member(
                            RuntimeValue::RustString,
                            FmtMethod::WriteString.as_str(),
                        ),
                        [receiver, operand],
                    );
                }
                if written == Written::Arguments {
                    return self.fmt_call(FmtMethod::WriteString, vec![receiver, operand]);
                }
                // A string held as an object grows as `push_str` and `push` grow it.
                if self.holds_string_objects() {
                    let method = match written {
                        Written::Char => StrMethod::Push,
                        Written::Text | Written::Arguments => StrMethod::PushStr,
                    };
                    let receiver = self.spill("stringWriter", receiver, &receiver_ir.ty);
                    let current = js.member(js.ident(&receiver), ReferenceField::Value.as_str());
                    let pushed = js.call(
                        self.runtime_member(RuntimeValue::RustString, method.as_str()),
                        [current, operand],
                    );
                    let target =
                        js.target_member(js.ident(&receiver), ReferenceField::Value.as_str());
                    self.push(js.expr_stmt(js.assign(target, pushed)));
                    return self.runtime_member(RuntimeValue::Fmt, FmtMethod::OkUnit.as_str());
                }
                let receiver = self.spill("stringWriter", receiver, &receiver_ir.ty);
                let current = js.member(js.ident(&receiver), ReferenceField::Value.as_str());
                let joined = js.binary(current, BinaryOperator::Addition, operand);
                let target = js.target_member(js.ident(&receiver), ReferenceField::Value.as_str());
                self.push(js.expr_stmt(js.assign(target, joined)));
                self.runtime_member(RuntimeValue::Fmt, FmtMethod::OkUnit.as_str())
            }
        }
    }
}
