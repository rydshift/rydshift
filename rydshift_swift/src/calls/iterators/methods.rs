//! Each adapter and consumer of `Iterator`, a method of the runtime's `Iter` on the iterator it
//! is called on.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::receivers::iterable_item;
use super::{Panics, gathers_vectors};
use crate::body::Lowering;
use crate::calls::proof_of;
use crate::swift::{Argument, Expression as SwiftExpression, Literal};
use crate::types::changed_in_place;
use crate::types::iterators::yielded;

/// A method of an iterator: which, the iterator it is called on, the second it walks beside it,
/// what it is handed, and the expressions those came from.
pub(super) struct Method<'ir> {
    pub(super) function: IterFunction,
    pub(super) iterator: SwiftExpression,
    pub(super) other: Option<SwiftExpression>,
    pub(super) rest: Vec<SwiftExpression>,
    pub(super) others: &'ir [Expression],
    pub(super) receiver: &'ir Expression,
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn iter_method(
        &mut self,
        Method {
            function,
            iterator,
            other,
            rest,
            others,
            receiver,
        }: Method<'ir>,
        call: &'ir Call,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // References that keep where they lie are read as the values they refer to where the
        // items are copied, cloned or accumulated.
        let held_items = matches!(
            function,
            IterFunction::Copied | IterFunction::Cloned | IterFunction::Sum | IterFunction::Product
        ) && yielded(&receiver.ty)
            .is_some_and(|item| self.module.held_reference(&item));
        let iterator = if held_items && function != IterFunction::Copied {
            iterator.member("placedValues").call(Vec::new())
        } else {
            iterator
        };
        let call_method = |name: &str, arguments: Vec<SwiftExpression>, panics: Panics| {
            let called = iterator.clone().member(name).call(arguments);
            match panics {
                Panics::Never => called,
                Panics::May => called.tried(),
            }
        };
        let witness = |lowering: &Self, by: StdTrait| -> Option<SwiftExpression> {
            let Some(proof) = proof_of(&call.proofs, by) else {
                lowering.module.error(
                    span,
                    "rydshift: an iterator method without the impl it handles its items by",
                );
                return None;
            };
            Some(SwiftExpression::Metatype(
                lowering.module.witness_type(proof, span)?,
            ))
        };
        let compare = |lowering: &Self, name: &str, by: StdTrait| -> Option<SwiftExpression> {
            let compared = witness(lowering, by)?;
            let Some(other) = other.clone() else {
                lowering.module.error(
                    span,
                    "rydshift: a method of two iterators without the second",
                );
                return None;
            };
            Some(
                iterator
                    .clone()
                    .member(name)
                    .call(vec![other, compared])
                    .tried(),
            )
        };
        Some(match function {
            IterFunction::Map => {
                // One that takes where it is called is handed where each of the map's methods does.
                let label = others
                    .first()
                    .is_some_and(|mapper| self.module.takes_locations(&mapper.ty))
                    .then(|| "located".to_owned());
                iterator.member("map").call_with(
                    rest.into_iter()
                        .map(|value| Argument {
                            label: label.clone(),
                            value,
                        })
                        .collect(),
                )
            }
            IterFunction::Filter => call_method("filter", rest, Panics::Never),
            IterFunction::FilterMap => call_method("filterMap", rest, Panics::Never),
            IterFunction::MapWhile => call_method("mapWhile", rest, Panics::Never),
            IterFunction::Enumerate => call_method("enumerate", rest, Panics::Never),
            IterFunction::Take => call_method("take", rest, Panics::Never),
            IterFunction::Skip => call_method("skip", rest, Panics::Never),
            IterFunction::TakeWhile => call_method("takeWhile", rest, Panics::Never),
            IterFunction::SkipWhile => call_method("skipWhile", rest, Panics::Never),
            IterFunction::StepBy => call_method("stepBy", rest, Panics::May),
            IterFunction::Rev => call_method("rev", rest, Panics::Never),
            IterFunction::Inspect => call_method("inspect", rest, Panics::Never),
            IterFunction::Fuse => call_method("fuse", rest, Panics::Never),
            IterFunction::FuseFused => call_method("fuseFused", rest, Panics::Never),
            IterFunction::Peekable => call_method("peekable", rest, Panics::Never),
            IterFunction::Copied if held_items => call_method("placedCopied", rest, Panics::Never),
            IterFunction::Copied => call_method("copied", rest, Panics::Never),
            IterFunction::Cloned => call_method(
                "cloned",
                vec![witness(self, StdTrait::Clone)?],
                Panics::Never,
            ),
            IterFunction::Zip | IterFunction::Chain => {
                let other = self.other_iterator(rest.into_iter().next(), others, call, span)?;
                // A zip reads how many each side holds where it reads them by position.
                let (name, panics) = if function == IterFunction::Zip {
                    ("zip", Panics::May)
                } else {
                    ("chain", Panics::Never)
                };
                call_method(name, vec![other], panics)
            }
            IterFunction::Scan => {
                let state = others.first().map(|state| &state.ty);
                let mut handed = rest;
                if let Some(state) = state {
                    handed.extend(self.glue_drop(state, span)?);
                }
                let name = if state.is_some_and(changed_in_place) {
                    "scanObject"
                } else {
                    "scan"
                };
                call_method(name, handed, Panics::Never)
            }
            IterFunction::Flatten
            | IterFunction::FlattenFused
            | IterFunction::FlatMap
            | IterFunction::FlatMapFused => {
                let (into, holds) = self.flattened(function, output, call, span)?;
                let mut called = rest
                    .into_iter()
                    .map(Argument::unlabelled)
                    .collect::<Vec<_>>();
                called.push(Argument::unlabelled(into));
                called.push(Argument::unlabelled(holds));
                // The flattening's fuse keeps a `FusedIterator` once it ends, as Rust's does.
                called.push(Argument {
                    label: Some("keeps".to_owned()),
                    value: SwiftExpression::Literal(Literal::Bool(matches!(
                        function,
                        IterFunction::FlattenFused | IterFunction::FlatMapFused
                    ))),
                });
                let name = if function.maps_then_flattens() {
                    "flatMap"
                } else {
                    "flatten"
                };
                SwiftExpression::Call {
                    callee: Box::new(iterator.member(name)),
                    arguments: called,
                }
            }
            IterFunction::Count => call_method("count", rest, Panics::May),
            IterFunction::Last => call_method("last", rest, Panics::May),
            IterFunction::Fold => call_method("fold", rest, Panics::May),
            IterFunction::Rfold => call_method("rfold", rest, Panics::May),
            IterFunction::Reduce => call_method("reduce", rest, Panics::May),
            IterFunction::ForEach => call_method("forEach", rest, Panics::May),
            IterFunction::All => call_method("all", rest, Panics::May),
            IterFunction::Any => call_method("any", rest, Panics::May),
            IterFunction::Find => call_method("find", rest, Panics::May),
            IterFunction::Rfind => call_method("rfind", rest, Panics::May),
            IterFunction::FindMap => call_method("findMap", rest, Panics::May),
            IterFunction::Position => call_method("position", rest, Panics::May),
            IterFunction::Rposition => call_method("rposition", rest, Panics::May),
            IterFunction::MaxBy => call_method("maxBy", rest, Panics::May),
            IterFunction::MinBy => call_method("minBy", rest, Panics::May),
            IterFunction::Max | IterFunction::Min => {
                let compared = witness(self, StdTrait::Ord)?;
                // `Ord::max` and `Ord::min` take both items and drop the one they do not give.
                let item = match output {
                    Type::Std(StdType::Option, payload) => payload.first(),
                    _ => None,
                };
                let glue = match item {
                    Some(item) if self.module.has_glue(item, span)? => Some(
                        SwiftExpression::Metatype(self.module.drop_glue_type(item, span)?),
                    ),
                    Some(_) | None => None,
                };
                let name = match (function == IterFunction::Max, glue.is_some()) {
                    (true, true) => "maxDropping",
                    (true, false) => "max",
                    (false, true) => "minDropping",
                    (false, false) => "min",
                };
                call_method(
                    name,
                    std::iter::once(compared).chain(glue).collect(),
                    Panics::May,
                )
            }
            IterFunction::MaxByKey | IterFunction::MinByKey => {
                let key_drop = self.key_drop(call, StdTrait::Ord, span)?;
                let mut handed = rest;
                let drop_keyer = if handed.len() == 2 {
                    handed.pop()
                } else {
                    None
                };
                handed.push(witness(self, StdTrait::Ord)?);
                if key_drop.is_none() && drop_keyer.is_some() {
                    handed.push(SwiftExpression::Literal(Literal::Nil));
                }
                handed.extend(key_drop);
                handed.extend(drop_keyer);
                let name = if function == IterFunction::MaxByKey {
                    "maxByKey"
                } else {
                    "minByKey"
                };
                call_method(name, handed, Panics::May)
            }
            IterFunction::Partition | IterFunction::Unzip => {
                if !gathers_vectors(output) {
                    let mut handed = rest;
                    handed.extend(self.generic_gathering_handed(
                        function,
                        call,
                        output,
                        &receiver.ty,
                        span,
                    )?);
                    let name = if function == IterFunction::Partition {
                        "partitionInto"
                    } else {
                        "unzipInto"
                    };
                    return Some(call_method(name, handed, Panics::May));
                }
                let name = if function == IterFunction::Partition {
                    "partition"
                } else {
                    "unzip"
                };
                let mut handed = rest;
                handed.extend(self.vec_growths(call.layouts, span)?);
                call_method(name, handed, Panics::May)
            }
            IterFunction::TryFoldOption => call_method("tryFoldOption", rest, Panics::May),
            IterFunction::TryFoldResult => call_method("tryFoldResult", rest, Panics::May),
            IterFunction::TryRfoldOption => call_method("tryRfoldOption", rest, Panics::May),
            IterFunction::TryRfoldResult => call_method("tryRfoldResult", rest, Panics::May),
            IterFunction::TryFindOption => call_method("tryFindOption", rest, Panics::May),
            IterFunction::TryFindResult => call_method("tryFindResult", rest, Panics::May),
            IterFunction::TryReduceOption => call_method("tryReduceOption", rest, Panics::May),
            IterFunction::TryReduceResult => call_method("tryReduceResult", rest, Panics::May),
            IterFunction::TryForEachOption => call_method("tryForEachOption", rest, Panics::May),
            IterFunction::TryForEachResult => call_method("tryForEachResult", rest, Panics::May),
            IterFunction::IsSortedBy => call_method("isSortedBy", rest, Panics::May),
            IterFunction::IsSorted => call_method(
                "isSorted",
                vec![witness(self, StdTrait::PartialOrd)?],
                Panics::May,
            ),
            IterFunction::IsSortedByKey => {
                let key_drop = self.key_drop(call, StdTrait::PartialOrd, span)?;
                let mut handed = rest;
                handed.push(witness(self, StdTrait::PartialOrd)?);
                handed.extend(key_drop);
                call_method("isSortedByKey", handed, Panics::May)
            }
            IterFunction::Eq => compare(self, "eq", StdTrait::PartialEq)?,
            IterFunction::Ne => compare(self, "ne", StdTrait::PartialEq)?,
            IterFunction::Cmp => compare(self, "cmp", StdTrait::Ord)?,
            IterFunction::PartialCmp => compare(self, "partialCmp", StdTrait::PartialOrd)?,
            IterFunction::Lt => compare(self, "lt", StdTrait::PartialOrd)?,
            IterFunction::Le => compare(self, "le", StdTrait::PartialOrd)?,
            IterFunction::Gt => compare(self, "gt", StdTrait::PartialOrd)?,
            IterFunction::Ge => compare(self, "ge", StdTrait::PartialOrd)?,
            IterFunction::Next => call_method("next", rest, Panics::May),
            IterFunction::NextBack => call_method("nextBack", rest, Panics::May),
            IterFunction::Nth => call_method("nth", rest, Panics::May),
            IterFunction::NthBack => call_method("nthBack", rest, Panics::May),
            IterFunction::SizeHint => call_method("sizeHint", rest, Panics::May),
            IterFunction::Len => call_method("len", rest, Panics::May),
            IterFunction::IsEmpty => call_method("isEmpty", rest, Panics::May),
            IterFunction::IsPartitioned => call_method("isPartitioned", rest, Panics::May),
            IterFunction::PartitionInPlace => call_method("partitionInPlace", rest, Panics::May),
            // What a reference the crate keeps the place of peeks at lies in the iterator.
            IterFunction::Peek
                if matches!(output, Type::Std(StdType::Option, parts)
                    if parts.first().is_some_and(|part| self.module.held_reference(part))) =>
            {
                call_method("peekPlaced", rest, Panics::May)
            }
            IterFunction::Peek => call_method("peek", rest, Panics::May),
            // A `&mut` of an object that changes in place is the object, which `peek` hands.
            IterFunction::PeekMut => {
                let lends_object = matches!(
                    output,
                    Type::Std(StdType::Option, parts)
                        if matches!(parts.first(), Some(Type::Reference { pointee, .. }) if crate::types::changed_in_place(pointee))
                );
                call_method(
                    if lends_object { "peek" } else { "peekMut" },
                    rest,
                    Panics::May,
                )
            }
            IterFunction::NextIf => call_method("nextIf", rest, Panics::May),
            IterFunction::NextIfEq => {
                let mut handed = rest;
                handed.push(witness(self, StdTrait::PartialEq)?);
                call_method("nextIfEq", handed, Panics::May)
            }
            IterFunction::Sum | IterFunction::Product => {
                let accumulating = if function == IterFunction::Sum {
                    StdTrait::Sum
                } else {
                    StdTrait::Product
                };
                return self.accumulated(
                    function,
                    iterator,
                    output,
                    iterable_item(&receiver.ty).as_ref(),
                    proof_of(&call.proofs, accumulating),
                    span,
                );
            }
            IterFunction::CollectVec
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
            | IterFunction::CollectString
            | IterFunction::CollectOptionString
            | IterFunction::CollectResultString
            | IterFunction::CollectUnit
            | IterFunction::CollectOptionUnit
            | IterFunction::CollectResultUnit
            | IterFunction::CollectTokenTrees
            | IterFunction::CollectTokenStreams => {
                return self.gathered(iterator, output, &receiver.ty, None, span);
            }
            // A cycle clones the iterator it holds, as an adapter holds one.
            IterFunction::Cycle => {
                let Some(proof) = proof_of(&call.proofs, StdTrait::Clone) else {
                    self.module.error(
                        span,
                        "rydshift: an iterator method without the impl it handles its items by",
                    );
                    return None;
                };
                // What it gives names the items of one a bound hands in.
                let Some(item) = yielded(output) else {
                    self.module
                        .error(span, "rydshift: a cycle without the type of its items");
                    return None;
                };
                let cloning = self
                    .module
                    .held_clone_of(proof, self.ty(&item, span)?, span)?;
                call_method(
                    "cycle",
                    vec![SwiftExpression::Metatype(cloning)],
                    Panics::May,
                )
            }
            IterFunction::TryFold
            | IterFunction::TryForEach
            | IterFunction::TryRfold
            | IterFunction::TryFind
            | IterFunction::TryReduce => {
                self.module
                    .error(span, "rydshift: a `try_` method without its residual");
                return None;
            }
            IterFunction::ByRef
            | IterFunction::IntoIter
            | IterFunction::RepeatN
            | IterFunction::Repeat
            | IterFunction::Once
            | IterFunction::Empty
            | IterFunction::FromFn
            | IterFunction::OnceWith
            | IterFunction::RepeatWith
            | IterFunction::Successors => {
                self.module.error(
                    span,
                    "rydshift: an iterator method generated as a source of iterators",
                );
                return None;
            }
        })
    }
}
