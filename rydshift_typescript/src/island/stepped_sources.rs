//! The adapters an `Items` of a stepped iterator may be made by, read off the iterator's type:
//! what the runtime steps through as its own stepped iterators (a take, a skip, a step, a reverse,
//! a fuse, a cycle, a peek, a box) hands on the same items, and the first part past those is the
//! one adapter of the `Items`, whose own sources are `Items` of their own. So each `Items` is
//! handed at most one, and no two adapters of one kind ever share one.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::iterator_type::{Lender, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::decisions::IntegerHolding;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;
use super::super::runtime::island_iterators::IslandIterator;
use super::stepped_parts::Reading;
use super::wire::Crossing;

/// The type at `index` among those an iterator of `kind` holds, after what names it.
fn held(kind: StdIterator, arguments: &[Type], index: usize) -> Option<&Type> {
    arguments.get(
        1usize
            .saturating_add(kind.named_types().count())
            .saturating_add(index),
    )
}

/// The iterator a flattening adapter of `kind` makes of each item, last of what names it.
fn inner(kind: StdIterator, arguments: &[Type]) -> Option<&Type> {
    arguments.get(kind.naming_count())
}

fn referenced(item: &Type) -> Type {
    Type::Reference {
        mutable: false,
        pointee: Box::new(item.clone()),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn island_iterator(&self, member: IslandIterator) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Island, member.as_str())
    }

    pub(super) fn iterator_codec(
        &self,
        member: IslandIterator,
        parts: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(self.island_iterator(member), parts)
    }

    /// Adds to `adapted` the adapter of the iterator `ty`, which yields `item`, or of the first
    /// part of it past the runtime's own stepped iterators.
    pub(super) fn adapted_by(
        &self,
        ty: &Type,
        item: &Type,
        proofs: &[Proof],
        span: SpanId,
        adapted: &mut Vec<JsExpression<'a>>,
    ) {
        let crossing = Crossing::Message(proofs);
        match ty {
            // A box of an iterator is the runtime's box of it, or the iterator itself.
            Type::Std(StdType::Box, arguments) => {
                if let Some(boxed) = arguments.first() {
                    self.adapted_by(boxed, item, proofs, span, adapted);
                }
            }
            Type::Std(StdType::Peekable, arguments) => {
                if let Some(source) = arguments.get(1) {
                    self.adapted_by(source, item, proofs, span, adapted);
                }
            }
            Type::Std(StdType::Iterated(kind), arguments) => {
                adapted.extend(self.iterated_adapter(*kind, arguments, item, proofs, span));
            }
            // A slice's windows and chunks cross as the slice they cut.
            Type::Std(StdType::Windows | StdType::Chunks, _) => {
                adapted.extend(self.slice_windows(item, proofs, span));
            }
            // A search of text, or its pieces after each line or between whitespace.
            Type::Std(StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines, _) => {
                adapted.push(
                    self.js
                        .call(self.island_member(IslandMember::TextSplits), []),
                );
            }
            // Each character beside the byte it starts at crosses into a crate that holds `usize`
            // exactly.
            Type::Std(StdType::CharIndices, _)
                if self.program.integers == IntegerHolding::Exact =>
            {
                adapted.push(self.js.call(
                    self.island_member(IslandMember::CharIndicesCrossed),
                    [self.counted_crossing(span)],
                ));
            }
            Type::Std(StdType::MapIntoKeys | StdType::MapIntoValues, _) => {
                adapted.push(self.iterator_codec(
                    IslandIterator::MapHalfIter,
                    vec![self.crossing_wire(ty, crossing, span)],
                ));
            }
            // An iterator of the program's is stepped through its record.
            Type::Adt(..) => adapted.extend(self.program_iterator_codec(ty, proofs, span)),
            // One generic code is handed the codec of is the iterator that codec copies.
            Type::Parameter(_) | Type::Projection { .. } => adapted.push(self.iterator_codec(
                IslandIterator::HandedIter,
                vec![
                    self.crossing_wire(ty, crossing, span),
                    self.kept_record(proofs, StdTrait::Clone, ty, span),
                ],
            )),
            // What lends a slice's, an option's or a map's elements, and text's characters and
            // bytes, are the runtime's own stepped iterators.
            Type::Std(..)
            | Type::Unit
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
            | Type::Host(_) => {}
        }
    }

    /// The codec of a slice's windows, each the slice of elements `item` borrows.
    fn slice_windows(
        &self,
        item: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let crossing = Crossing::Message(proofs);
        let Type::Slice(element) = item.peel_references() else {
            return Some(self.uncrossed(span, crossing, "a slice's windows of no slice"));
        };
        Some(self.iterator_codec(
            IslandIterator::SliceWindows,
            vec![self.crossing_wire(element, crossing, span)],
        ))
    }

    /// The `Items` of iterators yielding `item` that may be the iterator `source`.
    fn source_items(
        &self,
        item: &Type,
        source: Option<&Type>,
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let sources: Vec<&Type> = source.into_iter().collect();
        self.stepped_items(item, &sources, proofs, span)
    }

    /// The adapter of a standard iterator of `kind` whose type's arguments are `arguments`.
    fn iterated_adapter(
        &self,
        kind: StdIterator,
        arguments: &[Type],
        item: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let crossing = Crossing::Message(proofs);
        let part = |index: usize| held(kind, arguments, index);
        let wire = |ty: Option<&Type>| match ty {
            Some(ty) => self.crossing_wire(ty, crossing, span),
            None => self.uncrossed(span, crossing, "an iterator without what it holds"),
        };
        let clone = |ty: Option<&Type>| match ty {
            Some(ty) => self.kept_record(proofs, StdTrait::Clone, ty, span),
            None => self.js.undefined(),
        };
        let named = |index: usize| arguments.get(index.saturating_add(1));
        let codec = |member: IslandIterator, parts: Vec<JsExpression<'a>>| {
            Some(self.iterator_codec(member, parts))
        };
        // What keeps or hands each item to a function yields its source's.
        let kept_by = |member: IslandIterator| {
            codec(
                member,
                vec![
                    self.source_items(item, part(0), proofs, span),
                    wire(part(1)),
                    clone(part(1)),
                ],
            )
        };
        let mapped_by = |member: IslandIterator| {
            codec(
                member,
                vec![
                    self.source_items_named(named(0), part(0), proofs, span),
                    wire(part(1)),
                    clone(part(1)),
                ],
            )
        };
        let made_by = |member: IslandIterator| codec(member, vec![wire(part(0)), clone(part(0))]);
        let runs_by = |member: IslandIterator| {
            codec(member, vec![wire(part(0)), wire(part(1)), clone(part(1))])
        };
        let tree_operation = |member: IslandIterator| {
            let element = part(0)?;
            let set = Type::Std(StdType::BTreeSet, vec![element.clone()]);
            codec(member, vec![wire(Some(element)), wire(Some(&set))])
        };
        // What makes the program's strings is made again holding them as it holds them.
        let held_as = |member: IslandIterator| {
            let holding = if self.holds_string_objects() {
                "STRING_OBJECTS"
            } else {
                "PLAIN_STRINGS"
            };
            codec(
                member,
                vec![self.runtime_member(RuntimeValue::Env, holding)],
            )
        };
        match kind {
            // The runtime's own stepped iterators, which hand on what yields the same items.
            StdIterator::Take
            | StdIterator::Skip
            | StdIterator::StepBy
            | StdIterator::Rev
            | StdIterator::Fuse
            | StdIterator::Cycle => {
                let mut adapted = Vec::new();
                if let Some(source) = part(0) {
                    self.adapted_by(source, item, proofs, span, &mut adapted);
                }
                adapted.into_iter().next()
            }
            StdIterator::Owning(_)
            | StdIterator::Repeat
            | StdIterator::RepeatN
            | StdIterator::Once
            | StdIterator::Empty
            | StdIterator::BTreeSetRange
            | StdIterator::CharEscapeDefault
            | StdIterator::CharEscapeUnicode
            | StdIterator::Borrowing(
                Lender::Result
                | Lender::VecDeque
                | Lender::BinaryHeap
                | Lender::BTreeSet
                | Lender::HashSet
                | Lender::LinkedList
                | Lender::CharEscapeDebug,
            ) => None,
            StdIterator::Borrowing(
                Lender::ChunksExact | Lender::RChunks | Lender::RChunksExact,
            ) => self.slice_windows(item, proofs, span),
            StdIterator::StrPieces => self.text_pieces(item, span),
            StdIterator::Chain => codec(
                IslandIterator::Chained,
                vec![
                    self.source_items(item, part(0), proofs, span),
                    self.source_items(item, part(1), proofs, span),
                ],
            ),
            StdIterator::Zip => {
                let Type::Tuple(pair) = item else {
                    return Some(self.uncrossed(span, crossing, "a zip of other than pairs"));
                };
                let [left, right] = pair.as_slice() else {
                    return Some(self.uncrossed(span, crossing, "a zip of other than pairs"));
                };
                Some(self.js.call(
                    self.island_member(IslandMember::Zipped),
                    [
                        self.source_items(left, part(0), proofs, span),
                        self.source_items(right, part(1), proofs, span),
                    ],
                ))
            }
            StdIterator::Enumerate => {
                let Type::Tuple(pair) = item else {
                    return Some(self.uncrossed(
                        span,
                        crossing,
                        "an enumeration of other than pairs",
                    ));
                };
                let [_, counted] = pair.as_slice() else {
                    return Some(self.uncrossed(
                        span,
                        crossing,
                        "an enumeration of other than pairs",
                    ));
                };
                let source = self.source_items(counted, part(0), proofs, span);
                Some(match self.program.integers {
                    IntegerHolding::Number => self
                        .js
                        .call(self.island_member(IslandMember::Enumerated), [source]),
                    IntegerHolding::Bigint => self
                        .js
                        .call(self.island_member(IslandMember::EnumeratedWide), [source]),
                    // The runtime counts by number, and its items cross into the crate.
                    IntegerHolding::Exact => self.js.call(
                        self.island_member(IslandMember::EnumeratedCrossed),
                        [source, self.counted_crossing(span)],
                    ),
                })
            }
            // What clones or copies its source's items is kept the record of the item's `Clone`
            // or `Copy`, and yields what that source yields a reference to.
            StdIterator::Cloned => Some(self.js.call(
                self.island_member(IslandMember::ClonedItems),
                [
                    self.source_items(&referenced(item), part(0), proofs, span),
                    self.kept_record(proofs, StdTrait::Clone, item, span),
                ],
            )),
            StdIterator::Copied => Some(
                self.js.call(
                    self.island_member(IslandMember::CopiedItems),
                    [
                        self.source_items(&referenced(item), part(0), proofs, span),
                        self.copy_function(item, proofs, span)
                            .unwrap_or_else(|| self.js.undefined()),
                    ],
                ),
            ),
            // What keeps or hands each item to a function yields its source's.
            StdIterator::Filter => kept_by(IslandIterator::Filtered),
            StdIterator::Inspect => kept_by(IslandIterator::Inspected),
            StdIterator::TakeWhile => kept_by(IslandIterator::TakenWhile),
            StdIterator::SkipWhile => kept_by(IslandIterator::SkippedWhile),
            StdIterator::Map => {
                let tracked =
                    matches!(part(1), Some(Type::Function { caller, .. }) if caller.tracks());
                codec(
                    IslandIterator::Mapped,
                    vec![
                        self.source_items_named(named(0), part(0), proofs, span),
                        wire(part(1)),
                        if tracked {
                            wire(part(1))
                        } else {
                            self.js.undefined()
                        },
                        clone(part(1)),
                    ],
                )
            }
            StdIterator::FilterMap => mapped_by(IslandIterator::FilterMapped),
            StdIterator::MapWhile => mapped_by(IslandIterator::MappedWhile),
            StdIterator::Scan => {
                let state = named(1);
                let borrow = if state.is_some_and(|state| self.reference_is_boxed(state)) {
                    IslandIterator::ScanReference
                } else {
                    IslandIterator::ScanValue
                };
                codec(
                    IslandIterator::Scanned,
                    vec![
                        self.source_items_named(named(0), part(0), proofs, span),
                        wire(state),
                        wire(part(2)),
                        self.island_iterator(borrow),
                        state
                            .and_then(|state| self.drop_function(state))
                            .unwrap_or_else(|| self.js.undefined()),
                        clone(state),
                        clone(part(2)),
                    ],
                )
            }
            StdIterator::Flatten => codec(
                IslandIterator::Flattened,
                vec![
                    self.source_items_named(named(0), part(0), proofs, span),
                    self.source_items(item, inner(kind, arguments), proofs, span),
                    self.flattened_made(named(0), item, proofs, span),
                ],
            ),
            StdIterator::FlatMap => codec(
                IslandIterator::FlatMapped,
                vec![
                    self.source_items_named(named(0), part(0), proofs, span),
                    wire(part(2)),
                    self.source_items(item, inner(kind, arguments), proofs, span),
                    self.flattened_made(named(1), item, proofs, span),
                    clone(part(2)),
                ],
            ),
            StdIterator::DecodeUtf16 => codec(
                IslandIterator::DecodedUtf16,
                vec![self.source_items(&Type::Int(IntType::U16), part(0), proofs, span)],
            ),
            StdIterator::FromFn => made_by(IslandIterator::FromFn),
            StdIterator::OnceWith => made_by(IslandIterator::OnceWith),
            StdIterator::RepeatWith => made_by(IslandIterator::RepeatWith),
            StdIterator::Successors => codec(
                IslandIterator::Successors,
                vec![
                    self.source_items(item, None, proofs, span),
                    wire(part(1)),
                    clone(part(1)),
                ],
            ),
            StdIterator::ChunkBy => runs_by(IslandIterator::ChunkBy),
            StdIterator::SlicePieces => runs_by(IslandIterator::SlicePieces),
            StdIterator::BTreeSetDifference => tree_operation(IslandIterator::BtreeDifference),
            StdIterator::BTreeSetIntersection => tree_operation(IslandIterator::BtreeIntersection),
            StdIterator::BTreeSetUnion => tree_operation(IslandIterator::BtreeUnion),
            StdIterator::BTreeSetSymmetricDifference => {
                tree_operation(IslandIterator::BtreeSymmetricDifference)
            }
            StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference => {
                let (element, state) = (part(0)?, part(1)?);
                let set = Type::Std(StdType::HashSet, vec![element.clone(), state.clone()]);
                codec(
                    IslandIterator::HashSetOperation,
                    vec![wire(Some(element)), wire(Some(&set))],
                )
            }
            StdIterator::StrEscapeDebug => {
                self.escapes(Type::Char, IslandIterator::EscapeCharDebug, proofs, span)
            }
            StdIterator::StrEscapeDefault => {
                self.escapes(Type::Char, IslandIterator::EscapeCharDefault, proofs, span)
            }
            StdIterator::StrEscapeUnicode => {
                self.escapes(Type::Char, IslandIterator::EscapeCharUnicode, proofs, span)
            }
            StdIterator::EscapeAscii => self.escapes(
                Type::Int(IntType::U8),
                IslandIterator::EscapeByte,
                proofs,
                span,
            ),
            StdIterator::EncodeUtf16 => codec(IslandIterator::EncodedUtf16, Vec::new()),
            StdIterator::Utf8Chunks => codec(IslandIterator::Utf8Chunks, Vec::new()),
            StdIterator::PathComponents => codec(IslandIterator::PathComponents, Vec::new()),
            StdIterator::PathIter => codec(IslandIterator::PathIter, Vec::new()),
            StdIterator::PathAncestors => codec(IslandIterator::PathAncestors, Vec::new()),
            StdIterator::SplitPaths => codec(IslandIterator::SplitPaths, Vec::new()),
            StdIterator::ArgsOs => codec(IslandIterator::ArgsOs, Vec::new()),
            StdIterator::VarsOs => codec(IslandIterator::VarsOs, Vec::new()),
            StdIterator::Args => held_as(IslandIterator::Args),
            StdIterator::Vars => held_as(IslandIterator::Vars),
            StdIterator::IoBytes => self.reader_iterator(Reading::Bytes, named(0)?, proofs, span),
            StdIterator::IoLines => self.reader_iterator(Reading::Lines, named(0)?, proofs, span),
            StdIterator::IoSplit => self.reader_iterator(Reading::Split, named(0)?, proofs, span),
            // What borrows mutably, drains or holds an operating system's handle is no message's.
            StdIterator::SlicePiecesMut
            | StdIterator::ChunkByMut
            | StdIterator::Draining(_)
            | StdIterator::HashDrain
            | StdIterator::ReadDir
            | StdIterator::Borrowing(
                Lender::ChunksMut
                | Lender::OptionMut
                | Lender::ResultMut
                | Lender::VecDequeMut
                | Lender::MapMut
                | Lender::MapValuesMut
                | Lender::BTreeMapRangeMut
                | Lender::LinkedListMut,
            ) => Some(self.uncrossed(span, crossing, "an iterator of a place")),
        }
    }

    /// The `Items` of the source of an adapter that names what its source yields, `named`.
    fn source_items_named(
        &self,
        named: Option<&Type>,
        source: Option<&Type>,
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        match named {
            Some(item) => self.source_items(item, source, proofs, span),
            None => self.uncrossed(
                span,
                Crossing::Message(proofs),
                "an adapter without what its source yields",
            ),
        }
    }
}
