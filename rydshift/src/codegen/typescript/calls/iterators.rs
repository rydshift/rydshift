//! Iterator construction, adapters, and consumers.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::integer::IntMethod;
use super::super::runtime::iterator::IterMethod;
use super::super::runtime::iterator::{IteratorMethod, IteratorRecordMethod, NumericOpsField};
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::{DurationMethod, RuntimeValue};
use super::instantiate::instantiate_type;
use super::vec::element_of;
use crate::codegen::traits::Codegen;
use crate::ir::call::{Proof, ProofSource, TraitId};
use crate::ir::expression::Expression;
use crate::ir::operator::Overflow;
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::symbol::SpanId;
use crate::ir::types::{AssociatedTypeId, StdAssociatedType, Type};

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn iter_call(
        &self,
        function: IterFunction,
        impls: &[Proof],
        source_arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        if function == IterFunction::IntoIter {
            return match values.next() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: IntoIterator call without a value"),
            };
        }
        let Some(method) = iter_method(function) else {
            return self.rejected(span, "rydshift: a `try_` method without its residual");
        };
        // A source is a function of the runtime's `Iter`. One that repeats a value clones it.
        if is_source(function) {
            let mut arguments: Vec<_> = values.collect();
            if let Some(record) = impls
                .first()
                .and_then(|bound| self.trait_record(bound, span))
            {
                arguments.push(record);
            }
            // The value that is repeated is dropped when it is not taken.
            if function == IterFunction::RepeatN {
                arguments.extend(
                    source_arguments
                        .first()
                        .and_then(|value| self.drop_function(&value.ty, span)),
                );
            }
            return self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                arguments,
            );
        }
        let Some(mut receiver) = values.next() else {
            return self.rejected(span, "rydshift: iterator call without a receiver");
        };
        if let Some(bound) = impls
            .iter()
            .find(|bound| bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator))
            && let Some(record) = self.iterator_record(bound, span)
        {
            // An iterator that is taken by value is dropped by whatever it is wrapped in.
            let glue = source_arguments
                .first()
                .and_then(|iterator| self.drop_function(&iterator.ty, span));
            receiver = self.js.call(
                self.runtime_member(RuntimeValue::Iter, IteratorMethod::FromRecord.as_str()),
                [receiver, record].into_iter().chain(glue),
            );
        }
        if consumes_iterator(function)
            && matches!(
                source_arguments.first().map(|iterator| &iterator.ty),
                Some(Type::Reference { mutable: true, .. })
            )
        {
            receiver = self.js.call(
                self.runtime_member(RuntimeValue::Iter, IterMethod::ByRef.as_str()),
                [receiver],
            );
        }
        let mut arguments: Vec<JsExpression<'a>> = values.collect();
        // An option or a result is an iterator of what it holds only through its `iter`.
        if let Some(into) = self.flattened_into(function, impls) {
            arguments.push(into);
            let method = if function == IterFunction::Flatten {
                IterMethod::FlattenInto
            } else {
                IterMethod::FlatMapInto
            };
            return self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                std::iter::once(receiver).chain(arguments),
            );
        }
        if function == IterFunction::Map
            && let Some(Type::Reference {
                mutable: true,
                pointee,
            }) = source_arguments.get(1).map(|argument| &argument.ty)
            && self.reference_is_boxed(pointee)
            && let Some(callback) = arguments.first_mut()
        {
            let reference = std::mem::replace(callback, self.js.null());
            *callback = self.js.member(reference, ReferenceField::Value.as_str());
        }
        if matches!(function, IterFunction::Sum | IterFunction::Product) {
            let numeric = match output.peel_references() {
                // In a crate without overflow checks, a sum or a product of integers wraps.
                Type::Int(int) if self.krate.overflow == Overflow::Wrapping => {
                    let namespace = RuntimeValue::of_int(*int);
                    let field = |field: NumericOpsField, member: &str| {
                        (
                            field.as_str().to_owned(),
                            self.runtime_member(namespace, member),
                        )
                    };
                    self.js.object([
                        field(
                            NumericOpsField::SumIdentity,
                            NumericOpsField::SumIdentity.as_str(),
                        ),
                        field(
                            NumericOpsField::ProductIdentity,
                            NumericOpsField::ProductIdentity.as_str(),
                        ),
                        field(NumericOpsField::Add, IntMethod::WrappingAdd.as_str()),
                        field(NumericOpsField::Mul, IntMethod::WrappingMul.as_str()),
                    ])
                }
                Type::Int(int) => self.runtime(RuntimeValue::of_int(*int)),
                Type::Float(float) => self.runtime(RuntimeValue::of_float(*float)),
                Type::Std(StdType::Duration, _) if function == IterFunction::Sum => {
                    return self.js.call(
                        self.runtime_member(RuntimeValue::Duration, DurationMethod::Sum.as_str()),
                        [receiver],
                    );
                }
                _ => {
                    return self
                        .rejected(span, "rydshift: numeric iterator consumer for this type");
                }
            };
            arguments.push(numeric);
        }
        // Every proof but the iterator's own is a record the method takes for its items: to
        // copy, compare or order them.
        for bound in impls
            .iter()
            .filter(|bound| bound.trait_ref.trait_id != TraitId::Std(StdTrait::Iterator))
        {
            let Some(record) = self.trait_record(bound, span) else {
                return self.js.undefined();
            };
            arguments.push(record);
        }
        // The runtime drops the items a method consumes with the glue it is handed.
        let item = source_arguments
            .first()
            .and_then(|iterator| iterator.ty.iterator_item());
        if compares_iterators(function) {
            // Both sides are consumed, each with the glue of its own items.
            let own = item.and_then(|item| self.drop_function(item, span));
            // The other side is an iterator, or a collection handed over by value.
            let other = source_arguments
                .get(1)
                .and_then(|other| {
                    other.ty.iterator_item().or_else(|| {
                        (!matches!(other.ty, Type::Reference { .. }))
                            .then(|| element_of(&other.ty))
                            .flatten()
                    })
                })
                .and_then(|item| self.drop_function(item, span));
            if own.is_some() || other.is_some() {
                arguments.push(own.unwrap_or_else(|| self.js.undefined()));
                arguments.extend(other);
            }
        } else if matches!(
            function,
            IterFunction::CollectOptionVec | IterFunction::CollectResultVec
        ) {
            // What is gathered is the payload of each item.
            let gathered = if let Some(Type::Std(StdType::Option | StdType::Result, parts)) = item {
                parts.first()
            } else {
                None
            };
            arguments.extend(gathered.and_then(|gathered| self.drop_function(gathered, span)));
        } else if hands_item_glue(function) {
            arguments.extend(item.and_then(|item| self.drop_function(item, span)));
        }
        // An iterator method is a function of the runtime's `Iter` that takes the iterator first.
        self.js.call(
            self.runtime_member(RuntimeValue::Iter, method.as_str()),
            std::iter::once(receiver).chain(arguments),
        )
    }

    pub(in crate::codegen::typescript) fn iterator_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if matches!(
            bound.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        ) {
            return self.trait_record(bound, span);
        }
        let Type::Adt(symbol, _) = bound.trait_ref.self_ty.peel_references() else {
            let iterator = RecordParameter::Iterator.as_str();
            let next = self.js.arrow_expr(
                vec![JsParam {
                    name: iterator.to_string(),
                    ty: Some(self.compile_type(&bound.trait_ref.self_ty)),
                    optional: false,
                }],
                self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IteratorRecordMethod::Next.as_str()),
                    [self.js.ident(iterator)],
                ),
            );
            // A standard iterator's first type argument is its item.
            let item = match bound.trait_ref.self_ty.peel_references() {
                Type::Std(_, arguments) => arguments.first(),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            };
            return Some(self.iterator_record_value(next, item, span));
        };
        let Some(implementation) = self.index.implementation(bound.trait_ref.trait_id, *symbol)
        else {
            self.error(span, "rydshift: iterator implementation is unavailable");
            return None;
        };
        let Some(item_type) = implementation
            .associated_types
            .iter()
            .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Item))
        else {
            self.error(span, "rydshift: iterator implementation has no Item type");
            return None;
        };
        let Some(function) = implementation.functions.first() else {
            self.error(span, "rydshift: iterator implementation has no next method");
            return None;
        };
        let iterator = RecordParameter::Iterator.as_str();
        let next = self.js.arrow_expr(
            vec![JsParam {
                name: iterator.to_string(),
                ty: Some(self.compile_type(&bound.trait_ref.self_ty)),
                optional: false,
            }],
            self.js.call(
                self.symbol(function.symbol, span),
                [self.js.ident(iterator)],
            ),
        );
        let item = instantiate_type(&item_type.ty, &bound.type_arguments);
        Some(self.iterator_record_value(next, Some(&item), span))
    }

    /// `{ next, Item_drop }`: an `Iterator` record, with the glue of its items where they have
    /// some.
    fn iterator_record_value(
        &self,
        next: JsExpression<'a>,
        item: Option<&Type>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut members = vec![(IteratorRecordMethod::Next.as_str().to_string(), next)];
        let glue = item.and_then(|item| self.drop_function(item, span));
        let member =
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item));
        if let (Some(glue), Some(member)) = (glue, member) {
            members.push((member, glue));
        }
        self.js.object(members)
    }
}

/// The runtime member a function is: of an iterator, or of `Iter` itself for a source. None
/// for a conversion that leaves the iterator as it is, and for a `try_` method whose residual
/// was not resolved.
fn iter_method(function: IterFunction) -> Option<IterMethod> {
    Some(match function {
        IterFunction::IntoIter | IterFunction::TryFold | IterFunction::TryForEach => return None,
        IterFunction::RepeatN => IterMethod::RepeatN,
        IterFunction::Repeat => IterMethod::Repeat,
        IterFunction::Once => IterMethod::Once,
        IterFunction::Empty => IterMethod::Empty,
        IterFunction::FromFn => IterMethod::FromFn,
        IterFunction::Successors => IterMethod::Successors,
        IterFunction::Enumerate => IterMethod::Enumerate,
        IterFunction::Filter => IterMethod::Filter,
        IterFunction::Map => IterMethod::Map,
        IterFunction::Sum => IterMethod::Sum,
        IterFunction::Rev => IterMethod::Rev,
        IterFunction::CollectVec => IterMethod::CollectVec,
        IterFunction::CollectOptionVec => IterMethod::CollectOptionVec,
        IterFunction::CollectResultVec => IterMethod::CollectResultVec,
        IterFunction::CollectString => IterMethod::CollectString,
        IterFunction::Count => IterMethod::Count,
        IterFunction::Eq => IterMethod::Eq,
        IterFunction::Find => IterMethod::Find,
        IterFunction::Copied => IterMethod::Copied,
        IterFunction::All => IterMethod::All,
        IterFunction::Inspect => IterMethod::Inspect,
        IterFunction::Take => IterMethod::Take,
        IterFunction::FilterMap => IterMethod::FilterMap,
        IterFunction::Zip => IterMethod::Zip,
        IterFunction::Chain => IterMethod::Chain,
        IterFunction::Skip => IterMethod::Skip,
        IterFunction::TakeWhile => IterMethod::TakeWhile,
        IterFunction::SkipWhile => IterMethod::SkipWhile,
        IterFunction::StepBy => IterMethod::StepBy,
        IterFunction::Peekable => IterMethod::Peekable,
        IterFunction::Peek => IterMethod::Peek,
        IterFunction::Next => IterMethod::Next,
        IterFunction::FlatMap => IterMethod::FlatMap,
        IterFunction::Flatten => IterMethod::Flatten,
        IterFunction::Scan => IterMethod::Scan,
        IterFunction::Fold => IterMethod::Fold,
        IterFunction::TryFoldOption => IterMethod::TryFoldOption,
        IterFunction::TryFoldResult => IterMethod::TryFoldResult,
        IterFunction::Product => IterMethod::Product,
        IterFunction::Min => IterMethod::Min,
        IterFunction::Max => IterMethod::Max,
        IterFunction::MinByKey => IterMethod::MinByKey,
        IterFunction::MaxBy => IterMethod::MaxBy,
        IterFunction::Position => IterMethod::Position,
        IterFunction::Any => IterMethod::Any,
        IterFunction::Last => IterMethod::Last,
        IterFunction::Nth => IterMethod::Nth,
        IterFunction::Len => IterMethod::Len,
        IterFunction::Unzip => IterMethod::Unzip,
        IterFunction::Partition => IterMethod::Partition,
        IterFunction::Cloned => IterMethod::Cloned,
        IterFunction::MapWhile => IterMethod::MapWhile,
        IterFunction::Fuse => IterMethod::Fuse,
        IterFunction::ByRef => IterMethod::ByRef,
        IterFunction::Reduce => IterMethod::Reduce,
        IterFunction::FindMap => IterMethod::FindMap,
        IterFunction::Rposition => IterMethod::Rposition,
        IterFunction::MinBy => IterMethod::MinBy,
        IterFunction::MaxByKey => IterMethod::MaxByKey,
        IterFunction::ForEach => IterMethod::ForEach,
        IterFunction::SizeHint => IterMethod::SizeHint,
        IterFunction::NextBack => IterMethod::NextBack,
        IterFunction::NthBack => IterMethod::NthBack,
        IterFunction::Rfind => IterMethod::Rfind,
        IterFunction::Rfold => IterMethod::Rfold,
        IterFunction::Cycle => IterMethod::Cycle,
        IterFunction::NextIf => IterMethod::NextIf,
        IterFunction::NextIfEq => IterMethod::NextIfEq,
        IterFunction::TryForEachOption => IterMethod::TryForEachOption,
        IterFunction::TryForEachResult => IterMethod::TryForEachResult,
        IterFunction::Ne => IterMethod::Ne,
        IterFunction::Cmp => IterMethod::Cmp,
        IterFunction::PartialCmp => IterMethod::PartialCmp,
        IterFunction::Lt => IterMethod::PartialLt,
        IterFunction::Le => IterMethod::PartialLe,
        IterFunction::Gt => IterMethod::PartialGt,
        IterFunction::Ge => IterMethod::PartialGe,
        IterFunction::IsSorted => IterMethod::IsSorted,
    })
}

/// Whether the function makes an iterator from values, where every other one works on an
/// iterator.
fn is_source(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::RepeatN
            | IterFunction::Repeat
            | IterFunction::Once
            | IterFunction::Empty
            | IterFunction::FromFn
            | IterFunction::Successors
    )
}

/// Whether the runtime is handed the drop glue of the items this function drops.
pub(in crate::codegen::typescript) fn hands_item_glue(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::Filter
            | IterFunction::Count
            | IterFunction::Find
            | IterFunction::Skip
            | IterFunction::TakeWhile
            | IterFunction::SkipWhile
            | IterFunction::StepBy
            | IterFunction::Min
            | IterFunction::Max
            | IterFunction::MinBy
            | IterFunction::MinByKey
            | IterFunction::MaxBy
            | IterFunction::MaxByKey
            | IterFunction::Last
            | IterFunction::Nth
            | IterFunction::NthBack
            | IterFunction::Rfind
            | IterFunction::IsSorted
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
    ) || compares_iterators(function)
}

/// Whether the function walks two iterators side by side and consumes the items of both.
fn compares_iterators(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::Eq
            | IterFunction::Ne
            | IterFunction::Cmp
            | IterFunction::PartialCmp
            | IterFunction::Lt
            | IterFunction::Le
            | IterFunction::Gt
            | IterFunction::Ge
    )
}

/// Whether the method takes its iterator by value, and so drops it when it is done.
fn consumes_iterator(function: IterFunction) -> bool {
    !matches!(
        function,
        IterFunction::Next
            | IterFunction::NextBack
            | IterFunction::Nth
            | IterFunction::NthBack
            | IterFunction::Find
            | IterFunction::Rfind
            | IterFunction::FindMap
            | IterFunction::All
            | IterFunction::Any
            | IterFunction::Position
            | IterFunction::Rposition
            | IterFunction::TryFold
            | IterFunction::TryFoldOption
            | IterFunction::TryFoldResult
            | IterFunction::Peek
            | IterFunction::SizeHint
            | IterFunction::Len
            | IterFunction::ByRef
            | IterFunction::IntoIter
            | IterFunction::RepeatN
            | IterFunction::NextIf
            | IterFunction::NextIfEq
            | IterFunction::TryForEach
            | IterFunction::TryForEachOption
            | IterFunction::TryForEachResult
    )
}
