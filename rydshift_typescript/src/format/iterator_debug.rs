//! The `Debug` record of a standard iterator: the runtime's `IterDebug` record of its kind, made
//! of the records the proof nests of what the iterator holds, its items' or its source's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TrustedCapability};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

/// A record of the runtime's `IterDebug` namespace.
#[derive(Clone, Copy)]
enum IterDebugRecord {
    SliceIter,
    SliceIterMut,
    VecIntoIter,
    ArrayIntoIter,
    OptionIntoIter,
    OptionIter,
    Once,
    Empty,
    Bytes,
    Chars,
    CharIndices,
    Map,
    Filter,
    FilterMap,
    Rev,
    Inspect,
    Copied,
    Cloned,
    Enumerate,
    Take,
    Skip,
    TakeWhile,
    SkipWhile,
    StepBy,
    Fuse,
    Chain,
    Zip,
    OpaqueZip,
    AdaptiveZip,
    Peekable,
    Repeat,
    RepeatN,
}

impl IterDebugRecord {
    const fn as_str(self) -> &'static str {
        match self {
            Self::SliceIter => "sliceIter",
            Self::SliceIterMut => "sliceIterMut",
            Self::VecIntoIter => "vecIntoIter",
            Self::ArrayIntoIter => "arrayIntoIter",
            Self::OptionIntoIter => "optionIntoIter",
            Self::OptionIter => "optionIter",
            Self::Once => "once",
            Self::Empty => "empty",
            Self::Bytes => "bytes",
            Self::Chars => "chars",
            Self::CharIndices => "charIndices",
            Self::Map => "map",
            Self::Filter => "filter",
            Self::FilterMap => "filterMap",
            Self::Rev => "rev",
            Self::Inspect => "inspect",
            Self::Copied => "copied",
            Self::Cloned => "cloned",
            Self::Enumerate => "enumerate",
            Self::Take => "take",
            Self::Skip => "skip",
            Self::TakeWhile => "takeWhile",
            Self::SkipWhile => "skipWhile",
            Self::StepBy => "stepBy",
            Self::Fuse => "fuse",
            Self::Chain => "chain",
            Self::Zip => "zip",
            Self::OpaqueZip => "opaqueZip",
            Self::AdaptiveZip => "adaptiveZip",
            Self::Peekable => "peekable",
            Self::Repeat => "repeat",
            Self::RepeatN => "repeatN",
        }
    }
}

/// The record of a standard iterator of type `ty` and the positions among its proof's nested
/// proofs of the records it is made of; `None` for a type that is no such iterator.
fn record_of(ty: &Type) -> Option<(IterDebugRecord, &'static [usize])> {
    const NONE: &[usize] = &[];
    const FIRST: &[usize] = &[0];
    Some(match ty {
        Type::Std(StdType::SliceIter, _) => (IterDebugRecord::SliceIter, FIRST),
        Type::Std(StdType::SliceIterMut, _) => (IterDebugRecord::SliceIterMut, FIRST),
        Type::Std(StdType::OptionIter, _) => (IterDebugRecord::OptionIter, FIRST),
        Type::Std(StdType::Bytes, _) => (IterDebugRecord::Bytes, NONE),
        Type::Std(StdType::Chars, _) => (IterDebugRecord::Chars, NONE),
        Type::Std(StdType::CharIndices, _) => (IterDebugRecord::CharIndices, NONE),
        // The iterator it holds, then what it took a peek at.
        Type::Std(StdType::Peekable, _) => (IterDebugRecord::Peekable, &[0, 2]),
        Type::Std(StdType::Iterated(kind), _) => match kind {
            StdIterator::Owning(Owner::Vec) => (IterDebugRecord::VecIntoIter, FIRST),
            StdIterator::Owning(Owner::Array) => (IterDebugRecord::ArrayIntoIter, FIRST),
            StdIterator::Owning(Owner::Option) => (IterDebugRecord::OptionIntoIter, FIRST),
            StdIterator::Once => (IterDebugRecord::Once, FIRST),
            StdIterator::Empty => (IterDebugRecord::Empty, NONE),
            StdIterator::Map => (IterDebugRecord::Map, FIRST),
            StdIterator::Filter => (IterDebugRecord::Filter, FIRST),
            StdIterator::FilterMap => (IterDebugRecord::FilterMap, FIRST),
            StdIterator::Rev => (IterDebugRecord::Rev, FIRST),
            StdIterator::Inspect => (IterDebugRecord::Inspect, FIRST),
            StdIterator::Copied => (IterDebugRecord::Copied, FIRST),
            StdIterator::Cloned => (IterDebugRecord::Cloned, FIRST),
            StdIterator::Enumerate => (IterDebugRecord::Enumerate, FIRST),
            StdIterator::Take => (IterDebugRecord::Take, FIRST),
            StdIterator::Skip => (IterDebugRecord::Skip, FIRST),
            StdIterator::TakeWhile => (IterDebugRecord::TakeWhile, FIRST),
            StdIterator::SkipWhile => (IterDebugRecord::SkipWhile, FIRST),
            StdIterator::StepBy => (IterDebugRecord::StepBy, FIRST),
            StdIterator::Fuse => (IterDebugRecord::Fuse, FIRST),
            StdIterator::Repeat => (IterDebugRecord::Repeat, FIRST),
            StdIterator::RepeatN => (IterDebugRecord::RepeatN, FIRST),
            StdIterator::Chain => (IterDebugRecord::Chain, &[0, 1]),
            StdIterator::Zip => (IterDebugRecord::Zip, &[0, 1]),
            StdIterator::Cycle
            | StdIterator::MapWhile
            | StdIterator::Scan
            | StdIterator::FromFn
            | StdIterator::Successors
            | StdIterator::FlatMap
            | StdIterator::Flatten
            | StdIterator::Owning(Owner::Result | Owner::VecDeque | Owner::BinaryHeap)
            | StdIterator::Borrowing(_)
            | StdIterator::HashDrain
            | StdIterator::BTreeSetRange
            | StdIterator::StrPieces
            | StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference
            | StdIterator::BTreeSetDifference
            | StdIterator::BTreeSetIntersection
            | StdIterator::BTreeSetUnion
            | StdIterator::BTreeSetSymmetricDifference
            | StdIterator::StrEscapeDebug => return None,
        },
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
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => return None,
    })
}

impl<'a> TsCodegen<'_, 'a> {
    /// The `Debug` record of the standard iterator `bound` proves it of; `None` where its type
    /// is no iterator the runtime writes, and `Some(None)` where a record it is made of is not.
    pub(super) fn iterator_debug_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<Option<JsExpression<'a>>> {
        const ZIP_PARTS: &[usize] = &[0, 1];
        // A `Zip` of two iterators Rust reads by position writes its name alone.
        let (record, nested) = match bound.trusted {
            TrustedCapability::Yes if matches!(bound.source, ProofSource::OpaqueZip) => {
                (IterDebugRecord::OpaqueZip, &[][..])
            }
            TrustedCapability::Handed
                if matches!(
                    bound.trait_ref.self_ty,
                    Type::Std(StdType::Iterated(StdIterator::Zip), _)
                ) =>
            {
                (IterDebugRecord::AdaptiveZip, ZIP_PARTS)
            }
            TrustedCapability::No | TrustedCapability::Yes | TrustedCapability::Handed => {
                record_of(&bound.trait_ref.self_ty)?
            }
        };
        let mut records = Vec::with_capacity(nested.len());
        for index in nested {
            let Some(proof) = bound.nested.get(*index) else {
                self.error(
                    span,
                    "rydshift: an iterator's `Debug` without its nested proof",
                );
                return Some(None);
            };
            let Some(made) = self.fmt_record_for_bound(proof, span) else {
                return Some(None);
            };
            records.push(made);
        }
        let member = self.runtime_member(RuntimeValue::IterDebug, record.as_str());
        Some(Some(if nested.is_empty() {
            member
        } else {
            self.js.call(member, records)
        }))
    }
}
