//! The functions that make an iterator of values: `once`, `empty`, `from_fn`, `successors`,
//! `repeat`, `repeat_n`, `once_with` and `repeat_with`, each the runtime's.

use rydshift_ir::call::Call;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::calls::proof_of;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression};
use crate::types::iterators::yielded;

impl Lowering<'_, '_> {
    /// What a function that makes an iterator of values makes, where `function` is one.
    pub(super) fn iter_source(
        &mut self,
        function: IterFunction,
        call: &Call,
        output: &Type,
        values: &mut std::vec::IntoIter<SwiftExpression>,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let item = || -> Option<Type> { yielded(output) };
        let typed = |lowering: &Self, runtime: Runtime| -> Option<SwiftExpression> {
            let Some(item) = item() else {
                lowering
                    .module
                    .error(span, "rydshift: a source of iterators that yields nothing");
                return None;
            };
            Some(SwiftExpression::TypeName(
                runtime.ty(vec![lowering.ty(&item, span)?]),
            ))
        };
        let cloning = |lowering: &Self| -> Option<SwiftExpression> {
            let Some(proof) = proof_of(&call.proofs, StdTrait::Clone) else {
                lowering.module.error(
                    span,
                    "rydshift: a repeated value without the `Clone` it is cloned by",
                );
                return None;
            };
            Some(SwiftExpression::Metatype(
                lowering.module.witness_type(proof, span)?,
            ))
        };
        Some(match function {
            IterFunction::Once => {
                typed(self, Runtime::Iter).map(|iter| iter.member("once").call(values.collect()))
            }
            IterFunction::Empty => {
                typed(self, Runtime::Iter).map(|iter| iter.member("empty").call(Vec::new()))
            }
            IterFunction::FromFn => {
                typed(self, Runtime::FromFn).map(|made| made.call(values.collect()))
            }
            IterFunction::OnceWith => {
                typed(self, Runtime::OnceWith).map(|made| made.call(values.collect()))
            }
            IterFunction::RepeatWith => {
                typed(self, Runtime::RepeatWith).map(|made| made.call(values.collect()))
            }
            IterFunction::Successors => {
                typed(self, Runtime::Successors).map(|made| made.call(values.collect()))
            }
            // Each drops the value it repeats where it has a destructor: as the iterator drops,
            // and `repeat_n` at once where it repeats it no times.
            IterFunction::Repeat | IterFunction::RepeatN => (|| {
                let cloned = cloning(self)?;
                let iter = typed(self, Runtime::Iter)?;
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.push(cloned);
                let Some(repeated) = item() else {
                    self.module
                        .error(span, "rydshift: a source of iterators that yields nothing");
                    return None;
                };
                if function == IterFunction::Repeat {
                    return self.module.items_dropped(
                        iter.member("repeat").call(handed),
                        &repeated,
                        span,
                    );
                }
                if !self.module.has_glue(&repeated, span)? {
                    return Some(iter.member("repeatN").call(handed));
                }
                let mut arguments: Vec<Argument> =
                    handed.into_iter().map(Argument::unlabelled).collect();
                arguments.push(Argument {
                    label: Some("dropping".to_owned()),
                    value: self.module.dropping_closure(&repeated, span)?,
                });
                Some(
                    SwiftExpression::Call {
                        callee: Box::new(iter.member("repeatN")),
                        arguments,
                    }
                    .tried(),
                )
            })(),
            IterFunction::Enumerate
            | IterFunction::Filter
            | IterFunction::Map
            | IterFunction::Sum
            | IterFunction::Rev
            | IterFunction::CollectVec
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
            | IterFunction::CollectString
            | IterFunction::CollectOptionString
            | IterFunction::CollectResultString
            | IterFunction::CollectUnit
            | IterFunction::CollectOptionUnit
            | IterFunction::CollectResultUnit
            | IterFunction::CollectTokenTrees
            | IterFunction::CollectTokenStreams
            | IterFunction::Count
            | IterFunction::Eq
            | IterFunction::Find
            | IterFunction::Copied
            | IterFunction::All
            | IterFunction::Inspect
            | IterFunction::Take
            | IterFunction::FilterMap
            | IterFunction::Zip
            | IterFunction::Chain
            | IterFunction::Skip
            | IterFunction::TakeWhile
            | IterFunction::SkipWhile
            | IterFunction::StepBy
            | IterFunction::Peekable
            | IterFunction::Peek
            | IterFunction::PeekMut
            | IterFunction::Next
            | IterFunction::FlatMap
            | IterFunction::Flatten
            | IterFunction::Scan
            | IterFunction::Fold
            | IterFunction::TryFold
            | IterFunction::TryFoldOption
            | IterFunction::TryFoldResult
            | IterFunction::TryRfold
            | IterFunction::TryRfoldOption
            | IterFunction::TryRfoldResult
            | IterFunction::TryFind
            | IterFunction::TryFindOption
            | IterFunction::TryFindResult
            | IterFunction::TryReduce
            | IterFunction::TryReduceOption
            | IterFunction::TryReduceResult
            | IterFunction::Product
            | IterFunction::Min
            | IterFunction::Max
            | IterFunction::MinByKey
            | IterFunction::MaxBy
            | IterFunction::Position
            | IterFunction::Any
            | IterFunction::Last
            | IterFunction::Nth
            | IterFunction::Len
            | IterFunction::IsEmpty
            | IterFunction::IsPartitioned
            | IterFunction::PartitionInPlace
            | IterFunction::Unzip
            | IterFunction::Partition
            | IterFunction::Cloned
            | IterFunction::MapWhile
            | IterFunction::Fuse
            | IterFunction::FuseFused
            | IterFunction::FlattenFused
            | IterFunction::FlatMapFused
            | IterFunction::ByRef
            | IterFunction::Reduce
            | IterFunction::FindMap
            | IterFunction::Rposition
            | IterFunction::MinBy
            | IterFunction::MaxByKey
            | IterFunction::ForEach
            | IterFunction::SizeHint
            | IterFunction::NextBack
            | IterFunction::NthBack
            | IterFunction::Rfind
            | IterFunction::Rfold
            | IterFunction::Cycle
            | IterFunction::NextIf
            | IterFunction::NextIfEq
            | IterFunction::TryForEach
            | IterFunction::TryForEachOption
            | IterFunction::TryForEachResult
            | IterFunction::Ne
            | IterFunction::Cmp
            | IterFunction::PartialCmp
            | IterFunction::Lt
            | IterFunction::Le
            | IterFunction::Gt
            | IterFunction::Ge
            | IterFunction::IsSorted
            | IterFunction::IsSortedBy
            | IterFunction::IsSortedByKey
            | IterFunction::IntoIter => return None,
        })
    }
}
