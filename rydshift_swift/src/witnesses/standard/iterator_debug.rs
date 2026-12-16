use rydshift_ir::call::{Proof, TrustedCapability};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::{Lender, Owner, StdIterator};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::runtime_type;
use super::state_debug::runtime_named;
use crate::SwiftCodegen;
use crate::runtime::{Reading, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

impl SwiftCodegen<'_> {
    pub(super) fn iterator_debug_witness(
        &self,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let nested = |index: usize| -> Option<SwiftType> {
            let Some(inner) = proof.nested.get(index) else {
                self.error(
                    span,
                    "rydshift: an iterator's `Debug` without its nested proof",
                );
                return None;
            };
            self.witness_type(inner, span)
        };
        match ty {
            Type::Std(StdType::SliceIter | StdType::SliceIterMut, _) => {
                let Some(item_type) = types::iterators::yielded(ty) else {
                    self.error(
                        span,
                        "rydshift: an iterator's `Debug` without its item type",
                    );
                    return None;
                };
                let item = self.swift_type(&item_type, Some(span))?;
                let member = if matches!(ty, Type::Std(StdType::SliceIter, _)) {
                    "SliceIterDebug"
                } else {
                    "SliceIterMutDebug"
                };
                Some(runtime_type(Runtime::Elements, vec![item]).member(member, vec![nested(0)?]))
            }
            Type::Std(StdType::Chars, _) => {
                Some(Runtime::Chars.ty(Vec::new()).member("Debug", Vec::new()))
            }
            Type::Std(StdType::CharIndices, _) => Some(
                Runtime::CharIndices
                    .ty(Vec::new())
                    .member("Debug", Vec::new()),
            ),
            Type::Std(StdType::Bytes, _) => Some(
                runtime_type(
                    Runtime::Elements,
                    vec![types::integer(rydshift_ir::types::IntType::U8)],
                )
                .member("BytesDebug", Vec::new()),
            ),
            Type::Std(StdType::OptionIter, _) => {
                let Some(item_type) = types::iterators::yielded(ty) else {
                    self.error(
                        span,
                        "rydshift: an iterator's `Debug` without its item type",
                    );
                    return None;
                };
                Some(
                    runtime_type(
                        Runtime::Elements,
                        vec![self.swift_type(&item_type, Some(span))?],
                    )
                    .member("OptionIterDebug", vec![nested(0)?]),
                )
            }
            Type::Std(StdType::Peekable, arguments) => {
                let Some(item_type) = arguments.first() else {
                    self.error(
                        span,
                        "rydshift: an iterator's `Debug` without its item type",
                    );
                    return None;
                };
                Some(
                    Runtime::Peekable
                        .ty(vec![self.swift_type(item_type, Some(span))?])
                        .member(
                            "Debug",
                            vec![self.held_iterator_debug(proof, 0, span)?, nested(2)?],
                        ),
                )
            }
            // A map's pairs, keys or values as a list; a slice's chunks and windows what is left
            // of it.
            Type::Std(
                StdType::HashMapIter | StdType::HashMapIntoIter | StdType::BTreeMapRange,
                _,
            ) => self.entries_debug(proof, span),
            Type::Std(StdType::MapKeys | StdType::MapValues, _) => {
                self.listed_debug(ty, proof, span)
            }
            Type::Std(StdType::MapIntoKeys | StdType::MapIntoValues, arguments) => {
                self.half_debug(ty, arguments, proof, span)
            }
            Type::Std(StdType::StrSplit, _) => self.text_search_debug("StrSplit", ty, span),
            Type::Std(StdType::SplitWhitespace, _) => {
                self.text_search_debug("SplitWhitespace", ty, span)
            }
            Type::Std(StdType::Lines, _) => self.text_search_debug("StrLines", ty, span),
            Type::Std(StdType::Chunks, arguments) => {
                self.windows_debug("Chunks", ty, arguments, proof, span)
            }
            Type::Std(StdType::Windows, arguments) => {
                self.windows_debug("Windows", ty, arguments, proof, span)
            }
            Type::Std(StdType::Iterated(kind), arguments) => {
                self.iterated_debug(*kind, arguments, proof, span)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::Host(_) => None,
        }
    }

    fn iterated_debug(
        &self,
        kind: StdIterator,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(item_type) = arguments.first() else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without its item type",
            );
            return None;
        };
        let item = self.swift_type(item_type, Some(span))?;
        let source = |index: usize| {
            let Some(source_type) = arguments.get(index) else {
                self.error(
                    span,
                    "rydshift: an iterator's `Debug` without its source type",
                );
                return None;
            };
            self.swift_type(source_type, Some(span))
        };
        let nested = |index: usize| {
            let Some(inner) = proof.nested.get(index) else {
                self.error(
                    span,
                    "rydshift: an iterator's `Debug` without its nested proof",
                );
                return None;
            };
            self.witness_type(inner, span)
        };
        let held = |index: usize| self.held_iterator_debug(proof, index, span);
        let reader_debug = |reading: Reading| {
            Some(
                runtime_type(Runtime::Reading(reading), vec![source(1)?])
                    .member("Debug", vec![nested(0)?]),
            )
        };
        let one = |runtime: Runtime| {
            Some(runtime_type(runtime, vec![item.clone()]).member("Debug", vec![held(0)?]))
        };
        match kind {
            StdIterator::Owning(Owner::Vec) => Some(
                runtime_type(Runtime::Elements, vec![item])
                    .member("VecIntoIterDebug", vec![nested(0)?]),
            ),
            StdIterator::Owning(Owner::Array) => Some(
                runtime_type(Runtime::Elements, vec![item])
                    .member("ArrayIntoIterDebug", vec![nested(0)?]),
            ),
            StdIterator::Owning(Owner::Option) => Some(
                runtime_type(Runtime::Elements, vec![item])
                    .member("OptionIntoIterDebug", vec![nested(0)?]),
            ),
            StdIterator::Once => Some(
                runtime_type(Runtime::Elements, vec![item]).member("OnceDebug", vec![nested(0)?]),
            ),
            StdIterator::Empty => {
                Some(runtime_type(Runtime::Elements, vec![item]).member("EmptyDebug", Vec::new()))
            }
            StdIterator::Map => Some(
                runtime_type(Runtime::MapIter, vec![source(1)?, item])
                    .member("Debug", vec![held(0)?]),
            ),
            StdIterator::Filter => one(Runtime::FilterIter),
            StdIterator::FilterMap => Some(
                runtime_type(Runtime::FilterMapIter, vec![source(1)?, item])
                    .member("Debug", vec![held(0)?]),
            ),
            StdIterator::Enumerate => Some(
                runtime_type(
                    Runtime::EnumerateIter,
                    vec![self.held_iterator_item(proof, 0, span)?],
                )
                .member("Debug", vec![held(0)?]),
            ),
            StdIterator::Take => one(Runtime::TakeIter),
            StdIterator::Skip => one(Runtime::SkipIter),
            StdIterator::TakeWhile => one(Runtime::TakeWhileIter),
            StdIterator::SkipWhile => one(Runtime::SkipWhileIter),
            StdIterator::Rev => one(Runtime::RevIter),
            StdIterator::Fuse => one(Runtime::FuseIter),
            StdIterator::Inspect => one(Runtime::InspectIter),
            StdIterator::StepBy => one(Runtime::StepByIter),
            StdIterator::Repeat => Some(
                runtime_type(Runtime::Repeat, vec![item.clone()]).member("Debug", vec![nested(0)?]),
            ),
            StdIterator::RepeatN => Some(
                runtime_type(Runtime::RepeatN, vec![item.clone()])
                    .member("Debug", vec![nested(0)?]),
            ),
            StdIterator::Chain => Some(
                runtime_type(Runtime::ChainIter, vec![item])
                    .member("Debug", vec![held(0)?, held(1)?]),
            ),
            StdIterator::Zip => {
                let yielded = |index: usize| -> Option<SwiftType> {
                    let Some(Type::Tuple(items)) = arguments.first() else {
                        self.error(
                            span,
                            "rydshift: a `Zip` iterator's `Debug` without its pair of item types",
                        );
                        return None;
                    };
                    let Some(item) = items.get(index) else {
                        self.error(
                            span,
                            "rydshift: a `Zip` iterator's `Debug` without both item types",
                        );
                        return None;
                    };
                    self.swift_type(item, Some(span))
                };
                let member = match proof.trusted {
                    TrustedCapability::Handed => "AdaptiveDebug",
                    TrustedCapability::No | TrustedCapability::Yes => "Debug",
                };
                let debugged = |index: usize| {
                    Some(runtime_type(
                        Runtime::IterDebug,
                        vec![yielded(index)?, nested(index)?],
                    ))
                };
                Some(
                    runtime_type(Runtime::ZipIter, vec![yielded(0)?, yielded(1)?])
                        .member(member, vec![debugged(0)?, debugged(1)?]),
                )
            }
            StdIterator::Cloned => {
                Some(runtime_type(Runtime::ClonedIter, vec![item]).member("Debug", vec![held(0)?]))
            }
            StdIterator::Copied => {
                Some(runtime_type(Runtime::CopiedIter, vec![item]).member("Debug", vec![held(0)?]))
            }
            // What is left, its address read in the layout of the elements the site hands.
            StdIterator::Borrowing(Lender::ChunksMut) => {
                self.mutable_runs_debug(item_type, item, proof, span)
            }
            // The `Debug` of the reader each holds.
            StdIterator::IoBytes => reader_debug(Reading::IoBytes),
            StdIterator::IoLines => reader_debug(Reading::IoLines),
            StdIterator::IoSplit => reader_debug(Reading::IoSplit),
            StdIterator::Cycle
            | StdIterator::MapWhile
            | StdIterator::Scan
            | StdIterator::FromFn
            | StdIterator::Successors
            | StdIterator::FlatMap
            | StdIterator::Flatten
            | StdIterator::Owning(
                Owner::Result | Owner::VecDeque | Owner::BinaryHeap | Owner::LinkedList,
            )
            | StdIterator::Borrowing(
                Lender::Result
                | Lender::VecDeque
                | Lender::LinkedList
                | Lender::LinkedListMut
                | Lender::BinaryHeap
                | Lender::BTreeSet
                | Lender::HashSet
                | Lender::ChunksExact
                | Lender::RChunks
                | Lender::RChunksExact
                | Lender::CharEscapeDebug
                | Lender::OptionMut
                | Lender::ResultMut
                | Lender::VecDequeMut
                | Lender::MapMut
                | Lender::MapValuesMut
                | Lender::BTreeMapRangeMut,
            )
            | StdIterator::Owning(Owner::BTreeSet | Owner::HashSet)
            | StdIterator::Draining(_)
            | StdIterator::EncodeUtf16
            | StdIterator::CharEscapeDefault
            | StdIterator::AsciiEscapeDefault
            | StdIterator::CharEscapeUnicode
            | StdIterator::StrEscapeDefault
            | StdIterator::StrEscapeUnicode
            | StdIterator::DecodeUtf16
            | StdIterator::EscapeAscii
            | StdIterator::Utf8Chunks
            | StdIterator::CStrBytes
            | StdIterator::ChunkBy
            | StdIterator::ChunkByMut
            | StdIterator::Extracting(_)
            | StdIterator::OnceWith
            | StdIterator::RepeatWith
            | StdIterator::PathComponents
            | StdIterator::PathIter
            | StdIterator::PathAncestors
            | StdIterator::Args
            | StdIterator::ArgsOs
            | StdIterator::Vars
            | StdIterator::VarsOs
            | StdIterator::SplitPaths
            | StdIterator::ReadDir
            | StdIterator::CommandArgs
            | StdIterator::CommandEnvs
            | StdIterator::HashDrain
            | StdIterator::BTreeSetRange
            | StdIterator::StrPieces
            | StdIterator::SlicePieces
            | StdIterator::SlicePiecesMut
            | StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference
            | StdIterator::BTreeSetDifference
            | StdIterator::BTreeSetIntersection
            | StdIterator::BTreeSetUnion
            | StdIterator::BTreeSetSymmetricDifference
            | StdIterator::StrEscapeDebug => {
                self.stateful_debug(kind, arguments, &item, proof, span)
            }
        }
    }

    fn held_iterator_debug(&self, proof: &Proof, index: usize, span: SpanId) -> Option<SwiftType> {
        let Some(inner) = proof.nested.get(index) else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without its nested proof",
            );
            return None;
        };
        Some(runtime_type(
            Runtime::IterDebug,
            vec![
                self.held_iterator_item(proof, index, span)?,
                self.witness_type(inner, span)?,
            ],
        ))
    }

    fn held_iterator_item(&self, proof: &Proof, index: usize, span: SpanId) -> Option<SwiftType> {
        let Some(inner) = proof.nested.get(index) else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without its nested proof",
            );
            return None;
        };
        let Some(item) = types::iterators::yielded(&inner.trait_ref.self_ty) else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without its nested item type",
            );
            return None;
        };
        self.swift_type(&item, Some(span))
    }

    /// `Debug` of a slice's mutable runs of `item_type`, `&mut [T]`: the runtime's, over the
    /// `Debug` of `T` and the layout of `T` the proof's site hands, which its address reads.
    fn mutable_runs_debug(
        &self,
        item_type: &Type,
        item: SwiftType,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Type::Reference { pointee, .. } = item_type else {
            self.error(
                span,
                "rydshift: a slice's mutable runs whose item is no `&mut [T]`",
            );
            return None;
        };
        let Type::Slice(element) = pointee.as_ref() else {
            self.error(
                span,
                "rydshift: a slice's mutable runs whose item is no `&mut [T]`",
            );
            return None;
        };
        let Some(site) = proof.layouts else {
            self.error(
                span,
                "rydshift: the `Debug` of a slice's mutable runs without the layout of its elements",
            );
            return None;
        };
        let Some(element_debug) = proof.nested.first() else {
            self.error(
                span,
                "rydshift: the `Debug` of a slice's mutable runs without its elements'",
            );
            return None;
        };
        // Its `Debug` writes where the runs lie, which an array's window has where it has storage.
        self.context
            .addresses
            .borrow_mut()
            .read(&Type::Slice(element.clone()));
        let runs = runtime_named("ChunksMut", vec![self.swift_type(element, Some(span))?]).member(
            "Debug",
            vec![
                self.witness_type(element_debug, span)?,
                self.handed_layout_kind(site, span)?,
            ],
        );
        Some(runtime_type(Runtime::IterDebug, vec![item, runs]))
    }
}
