//! Range constructors and the methods on them.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::range::{RangeFunction, RangeKind};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::integer::IntField;
use super::super::runtime::scalars::RangeMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn inclusive_range(
        &self,
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.inclusive_range_of(
            arguments.first().map(|argument| &argument.ty),
            values.collect(),
        )
    }

    /// `start..=end` of the values `values`, of the type `element`.
    pub(crate) fn inclusive_range_of(
        &self,
        element: Option<&Type>,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let element = element.map(Type::peel_references);
        let mut range_arguments = values;
        let method = match element {
            Some(Type::Int(int)) => {
                range_arguments
                    .push(self.runtime(RuntimeValue::of_int(*int, self.program.integers)));
                RangeMethod::New
            }
            Some(Type::Char) => RangeMethod::Chars,
            Some(
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Str
                | Type::Float(_)
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. },
            )
            | None => RangeMethod::Bounds,
        };
        let type_arguments = if method == RangeMethod::Chars {
            Vec::new()
        } else {
            element
                .map(|element| vec![self.compile_type(element)])
                .unwrap_or_default()
        };
        self.js.call_typed(
            self.runtime_member(RuntimeValue::RangeInclusive, method.as_str()),
            type_arguments,
            range_arguments,
        )
    }

    pub(super) fn range_from(
        &self,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(argument) = arguments.first() else {
            return self.rejected(span, "rydshift: RangeFrom without an argument type");
        };
        let Some(start) = values.next() else {
            return self.rejected(span, "rydshift: RangeFrom without a start value");
        };
        self.range_from_of(&argument.ty, start)
    }

    /// `start..` of the value `start`, of the type `element`.
    pub(crate) fn range_from_of(
        &self,
        element: &Type,
        start: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match element.peel_references() {
            Type::Int(int) => {
                let namespace = self.runtime(RuntimeValue::of_int(*int, self.program.integers));
                let maximum = js.member(namespace, IntField::Maximum.as_str());
                js.call_typed(
                    self.runtime_member(RuntimeValue::RangeFrom, RangeMethod::New.as_str()),
                    vec![self.compile_type(element)],
                    [start, maximum],
                )
            }
            Type::Char => js.call(
                self.runtime_member(RuntimeValue::RangeFrom, RangeMethod::Chars.as_str()),
                [start],
            ),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Str
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => js.call_typed(
                self.runtime_member(RuntimeValue::RangeFrom, RangeMethod::Bounds.as_str()),
                vec![self.compile_type(element)],
                [start],
            ),
        }
    }

    pub(super) fn range_to(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::RangeTo, RangeMethod::New.as_str()),
            values,
        )
    }

    pub(super) fn range_to_inclusive(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::RangeToInclusive, RangeMethod::New.as_str()),
            values,
        )
    }

    pub(super) fn range_bound(
        &self,
        item: StdItem,
        kind: RangeKind,
        impls: &[Proof],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(record) = impls
            .first()
            .and_then(|bound| self.trait_record(bound, span))
        else {
            return self.rejected(span, "rydshift: range comparison without PartialOrd");
        };
        let namespace = match kind {
            RangeKind::Exclusive => RuntimeValue::Range,
            RangeKind::Inclusive => RuntimeValue::RangeInclusive,
            RangeKind::From => RuntimeValue::RangeFrom,
            RangeKind::To => RuntimeValue::RangeTo,
            RangeKind::ToInclusive => RuntimeValue::RangeToInclusive,
        };
        let method = match item {
            StdItem::Range(RangeFunction::Contains(_)) => RangeMethod::ContainsWith,
            StdItem::Range(RangeFunction::IsEmpty(_)) => RangeMethod::IsEmptyWith,
            StdItem::Cell(_)
            | StdItem::Any(_)
            | StdItem::Char(_)
            | StdItem::Clone(_)
            | StdItem::Collection(_)
            | StdItem::Cmp(_)
            | StdItem::Duration(_)
            | StdItem::Fmt(_)
            | StdItem::Future(_)
            | StdItem::Hint(_)
            | StdItem::Iter(_)
            | StdItem::Io(_)
            | StdItem::Layout(_)
            | StdItem::Mem(_)
            | StdItem::Net(_)
            | StdItem::Path(_)
            | StdItem::CStr(_)
            | StdItem::Env(_)
            | StdItem::Fs(_)
            | StdItem::Process(_)
            | StdItem::ProcMacro(_)
            | StdItem::SyncOnce(_)
            | StdItem::Num(_)
            | StdItem::Ops(_)
            | StdItem::OptionResult(_)
            | StdItem::Panic(_)
            | StdItem::Library(_)
            | StdItem::CollectionMethod(_)
            | StdItem::Range(
                RangeFunction::Inclusive
                | RangeFunction::From
                | RangeFunction::To
                | RangeFunction::ToInclusive
                | RangeFunction::Start
                | RangeFunction::End
                | RangeFunction::IntoInner,
            )
            | StdItem::Slice(_)
            | StdItem::SliceRuns(_)
            | StdItem::Once(_)
            | StdItem::String(_)
            | StdItem::Vec(_)
            | StdItem::Thread(_)
            | StdItem::Sync(_)
            | StdItem::Atomic(_)
            | StdItem::Unwind(_) => {
                return self.rejected(span, "rydshift: non-range item used as a range comparison");
            }
        };
        let mut arguments: Vec<_> = values.collect();
        arguments.push(record);
        js.call(self.runtime_member(namespace, method.as_str()), arguments)
    }

    pub(super) fn range_edge(
        &self,
        item: StdItem,
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let method = match item {
            StdItem::Range(RangeFunction::Start) => RangeMethod::Start,
            StdItem::Range(RangeFunction::End) => RangeMethod::End,
            StdItem::Range(RangeFunction::IntoInner) => RangeMethod::IntoInner,
            StdItem::Cell(_)
            | StdItem::Any(_)
            | StdItem::Char(_)
            | StdItem::Clone(_)
            | StdItem::Collection(_)
            | StdItem::Cmp(_)
            | StdItem::Duration(_)
            | StdItem::Fmt(_)
            | StdItem::Future(_)
            | StdItem::Hint(_)
            | StdItem::Iter(_)
            | StdItem::Io(_)
            | StdItem::Layout(_)
            | StdItem::Mem(_)
            | StdItem::Net(_)
            | StdItem::Path(_)
            | StdItem::CStr(_)
            | StdItem::Env(_)
            | StdItem::Fs(_)
            | StdItem::Process(_)
            | StdItem::ProcMacro(_)
            | StdItem::SyncOnce(_)
            | StdItem::Num(_)
            | StdItem::Ops(_)
            | StdItem::OptionResult(_)
            | StdItem::Panic(_)
            | StdItem::Library(_)
            | StdItem::CollectionMethod(_)
            | StdItem::Range(
                RangeFunction::Inclusive
                | RangeFunction::From
                | RangeFunction::To
                | RangeFunction::ToInclusive
                | RangeFunction::Contains(_)
                | RangeFunction::IsEmpty(_),
            )
            | StdItem::Slice(_)
            | StdItem::SliceRuns(_)
            | StdItem::Once(_)
            | StdItem::String(_)
            | StdItem::Vec(_)
            | StdItem::Thread(_)
            | StdItem::Sync(_)
            | StdItem::Atomic(_)
            | StdItem::Unwind(_) => {
                return self.rejected(span, "rydshift: non-range item used as a range edge");
            }
        };
        js.call(
            self.runtime_member(RuntimeValue::RangeInclusive, method.as_str()),
            values,
        )
    }
}
