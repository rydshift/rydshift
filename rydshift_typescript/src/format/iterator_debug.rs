//! The `Debug` record of a standard iterator: the runtime's `IterDebug` record of its kind, made
//! of the records the proof nests of what the iterator holds, its items' or its source's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId, TrustedCapability};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_type::{Drainer, Lender, Owner, StdIterator};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

/// A record of the runtime's `IterDebug` namespace.
#[derive(Clone, Copy, PartialEq, Eq)]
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
    IoBytes,
    IoLines,
    IoSplit,
    SlicePieces,
    SliceWindows,
    StrPieces,
    StrEscapeDebug,
    DequeIter,
    ListIter,
    ListIterMut,
    DequeIterMut,
    OptionIterMut,
    ResultIterMut,
    EntriesMut,
    ListedMut,
    SetIntoIter,
    VecDrain,
    StringDrain,
    DequeDrain,
    HeapDrain,
    CharEscapeDebug,
    Entries,
    Listed,
    HalfListed,
    HashDrainEntries,
    HashDrainListed,
    HashSetOperation,
    SetRange,
    ResultIter,
    ResultIntoIter,
    BTreeSetDifference,
    BTreeSetIntersection,
    BTreeSetUnion,
    BTreeSetSymmetricDifference,
    Cycle,
    MapWhile,
    Scan,
    FromFn,
    Successors,
    FlatMap,
    Flatten,
    CharEscapeDefault,
    CharEscapeUnicode,
    StrEscapeDefault,
    StrEscapeUnicode,
    EncodeUtf16,
    DecodeUtf16,
    Utf8Chunks,
    CStrBytes,
    CStrBytesUnsigned,
    EscapeAscii,
    ChunkBy,
    OnceWith,
    RepeatWith,
    /// The `Debug` of a program's iterator, as an adapter holding it writes it.
    Program,
    /// The `Debug` of a standard iterator the program holds as a mapping of the runtime's own.
    Crossed,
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
            Self::IoBytes => "ioBytes",
            Self::IoLines => "ioLines",
            Self::IoSplit => "ioSplit",
            Self::SlicePieces => "slicePieces",
            Self::SliceWindows => "sliceWindows",
            Self::StrPieces => "strPieces",
            Self::StrEscapeDebug => "strEscapeDebug",
            Self::DequeIter => "dequeIter",
            Self::ListIter => "listIter",
            Self::ListIterMut => "listIterMut",
            Self::DequeIterMut => "dequeIterMut",
            Self::OptionIterMut => "optionIterMut",
            Self::ResultIterMut => "resultIterMut",
            Self::EntriesMut => "entriesMut",
            Self::ListedMut => "listedMut",
            Self::SetIntoIter => "setIntoIter",
            Self::VecDrain => "vecDrain",
            Self::StringDrain => "stringDrain",
            Self::DequeDrain => "dequeDrain",
            Self::HeapDrain => "heapDrain",
            Self::CharEscapeDebug => "charEscapeDebug",
            Self::Entries => "entries",
            Self::Listed => "listed",
            Self::HalfListed => "halfListed",
            Self::HashDrainEntries => "hashDrainEntries",
            Self::HashDrainListed => "hashDrainListed",
            Self::HashSetOperation => "hashSetOperation",
            Self::SetRange => "setRange",
            Self::ResultIter => "resultIter",
            Self::ResultIntoIter => "resultIntoIter",
            Self::BTreeSetDifference => "btreeSetDifference",
            Self::BTreeSetIntersection => "btreeSetIntersection",
            Self::BTreeSetUnion => "btreeSetUnion",
            Self::BTreeSetSymmetricDifference => "btreeSetSymmetricDifference",
            Self::Cycle => "cycle",
            Self::MapWhile => "mapWhile",
            Self::Scan => "scan",
            Self::FromFn => "fromFn",
            Self::Successors => "successors",
            Self::FlatMap => "flatMap",
            Self::Flatten => "flatten",
            Self::CharEscapeDefault => "charEscapeDefault",
            Self::CharEscapeUnicode => "charEscapeUnicode",
            Self::StrEscapeDefault => "strEscapeDefault",
            Self::StrEscapeUnicode => "strEscapeUnicode",
            Self::EncodeUtf16 => "encodeUtf16",
            Self::DecodeUtf16 => "decodeUtf16",
            Self::Utf8Chunks => "utf8Chunks",
            Self::CStrBytes => "cStrBytes",
            Self::CStrBytesUnsigned => "cStrBytesUnsigned",
            Self::EscapeAscii => "escapeAscii",
            Self::ChunkBy => "chunkBy",
            Self::OnceWith => "onceWith",
            Self::RepeatWith => "repeatWith",
            Self::Program => "program",
            Self::Crossed => "crossed",
        }
    }
}

impl IterDebugRecord {
    /// Whether the record is made of the record of the elements the iterator holds, generic at
    /// the element alone.
    const fn of_element(self) -> bool {
        matches!(
            self,
            Self::SliceIter
                | Self::SliceIterMut
                | Self::VecIntoIter
                | Self::ArrayIntoIter
                | Self::OptionIntoIter
                | Self::OptionIter
                | Self::OptionIterMut
                | Self::Once
                | Self::Repeat
                | Self::RepeatN
        )
    }
}

/// Which of a proof's nested proofs a record is made of.
#[derive(Clone, Copy)]
enum Parts {
    /// Those at these positions.
    At(&'static [usize]),
    /// Each of `Debug`, in order: the impl bounds traits of other kinds among them.
    Debugs,
}

/// The record of a standard iterator of type `ty` and which of its proof's nested proofs the
/// records it is made of are; `None` for a type that is no such iterator.
fn record_of(ty: &Type) -> Option<(IterDebugRecord, Parts)> {
    const NONE: Parts = Parts::At(&[]);
    const FIRST: Parts = Parts::At(&[0]);
    Some(match ty {
        Type::Std(StdType::SliceIter, _) => (IterDebugRecord::SliceIter, FIRST),
        Type::Std(StdType::SliceIterMut, _) => (IterDebugRecord::SliceIterMut, FIRST),
        Type::Std(StdType::OptionIter, _) => (IterDebugRecord::OptionIter, FIRST),
        Type::Std(StdType::Bytes, _) => (IterDebugRecord::Bytes, NONE),
        Type::Std(StdType::Chars, _) => (IterDebugRecord::Chars, NONE),
        Type::Std(StdType::CharIndices, _) => (IterDebugRecord::CharIndices, NONE),
        // The iterator it holds, then what it took a peek at.
        Type::Std(StdType::Peekable, _) => (IterDebugRecord::Peekable, Parts::At(&[0, 2])),
        // The elements of the slice each windows.
        Type::Std(StdType::Chunks | StdType::Windows, _) => (IterDebugRecord::SliceWindows, FIRST),
        // A search of text writes its searcher's state, by the runtime's class it is.
        Type::Std(StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines, _) => {
            (IterDebugRecord::StrPieces, NONE)
        }
        // A map's pairs, by the keys' and the values' records; its keys or its values.
        Type::Std(StdType::HashMapIter | StdType::HashMapIntoIter | StdType::BTreeMapRange, _) => {
            (IterDebugRecord::Entries, Parts::At(&[0, 1]))
        }
        Type::Std(StdType::MapKeys | StdType::MapValues, _) => (IterDebugRecord::Listed, FIRST),
        Type::Std(StdType::MapIntoKeys | StdType::MapIntoValues, _) => {
            (IterDebugRecord::HalfListed, FIRST)
        }
        Type::Std(StdType::Iterated(kind), arguments) => match kind {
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
            StdIterator::Chain => (IterDebugRecord::Chain, Parts::At(&[0, 1])),
            StdIterator::Zip => (IterDebugRecord::Zip, Parts::At(&[0, 1])),
            StdIterator::Owning(Owner::Result) => (IterDebugRecord::ResultIntoIter, FIRST),
            // A deque's iterator writes what each of its two slices' iterators has left; a heap's
            // its elements in the heap's order, as a slice's and a vector's write theirs.
            StdIterator::Borrowing(Lender::VecDeque) => (IterDebugRecord::DequeIter, FIRST),
            // A list's iterators write what they have left as a list, and the borrowing ones how
            // much.
            StdIterator::Borrowing(Lender::LinkedList) | StdIterator::Owning(Owner::LinkedList) => {
                (IterDebugRecord::ListIter, FIRST)
            }
            StdIterator::Borrowing(Lender::LinkedListMut) => (IterDebugRecord::ListIterMut, FIRST),
            StdIterator::Owning(Owner::VecDeque | Owner::BinaryHeap) => {
                (IterDebugRecord::VecIntoIter, FIRST)
            }
            StdIterator::Borrowing(Lender::BinaryHeap) => (IterDebugRecord::SliceIter, FIRST),
            // What lends mutably writes what each place it lends holds.
            StdIterator::Borrowing(Lender::VecDequeMut) => (IterDebugRecord::DequeIterMut, FIRST),
            StdIterator::Borrowing(Lender::OptionMut) => (IterDebugRecord::OptionIterMut, FIRST),
            StdIterator::Borrowing(Lender::ResultMut) => (IterDebugRecord::ResultIterMut, FIRST),
            StdIterator::Borrowing(Lender::MapMut | Lender::BTreeMapRangeMut) => {
                (IterDebugRecord::EntriesMut, Parts::At(&[0, 1]))
            }
            StdIterator::Borrowing(Lender::MapValuesMut) => (IterDebugRecord::ListedMut, FIRST),
            StdIterator::Owning(Owner::BTreeSet) => (IterDebugRecord::SetIntoIter, FIRST),
            StdIterator::Owning(Owner::HashSet) => (IterDebugRecord::Listed, FIRST),
            StdIterator::Draining(Drainer::Vec) => (IterDebugRecord::VecDrain, FIRST),
            StdIterator::Draining(Drainer::BinaryHeap) => (IterDebugRecord::HeapDrain, FIRST),
            // A string's drain writes the text it has left, a deque's the counts it keeps.
            StdIterator::Draining(Drainer::String) => (IterDebugRecord::StringDrain, NONE),
            StdIterator::Draining(Drainer::VecDeque) => (IterDebugRecord::DequeDrain, NONE),
            StdIterator::Borrowing(Lender::Result) => (IterDebugRecord::ResultIter, FIRST),
            StdIterator::Borrowing(Lender::HashSet) => (IterDebugRecord::Listed, FIRST),
            // A B-tree set's iterator writes itself as a slice's does.
            StdIterator::Borrowing(Lender::BTreeSet) => (IterDebugRecord::SliceIter, FIRST),
            StdIterator::BTreeSetRange => (IterDebugRecord::SetRange, FIRST),
            // A hash table's drain of pairs is handed the keys' and the values' records.
            StdIterator::HashDrain => (IterDebugRecord::HashDrainListed, Parts::Debugs),
            StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference => {
                (IterDebugRecord::HashSetOperation, Parts::Debugs)
            }
            StdIterator::BTreeSetDifference => (IterDebugRecord::BTreeSetDifference, Parts::Debugs),
            StdIterator::BTreeSetIntersection => {
                (IterDebugRecord::BTreeSetIntersection, Parts::Debugs)
            }
            StdIterator::BTreeSetUnion => (IterDebugRecord::BTreeSetUnion, Parts::Debugs),
            StdIterator::BTreeSetSymmetricDifference => {
                (IterDebugRecord::BTreeSetSymmetricDifference, Parts::Debugs)
            }
            StdIterator::Cycle => (IterDebugRecord::Cycle, FIRST),
            StdIterator::MapWhile => (IterDebugRecord::MapWhile, FIRST),
            // The iterator it adapts, then its state.
            StdIterator::Scan => (IterDebugRecord::Scan, Parts::At(&[0, 1])),
            StdIterator::FromFn => (IterDebugRecord::FromFn, NONE),
            StdIterator::Successors => (IterDebugRecord::Successors, FIRST),
            // The iterator it adapts, then the inner iterator it holds.
            StdIterator::FlatMap => (IterDebugRecord::FlatMap, Parts::Debugs),
            StdIterator::Flatten => (IterDebugRecord::Flatten, Parts::Debugs),
            // The reader each holds.
            StdIterator::IoBytes => (IterDebugRecord::IoBytes, FIRST),
            StdIterator::IoLines => (IterDebugRecord::IoLines, FIRST),
            StdIterator::IoSplit => (IterDebugRecord::IoSplit, FIRST),
            // The elements of the slice each cuts.
            StdIterator::SlicePieces | StdIterator::SlicePiecesMut => {
                (IterDebugRecord::SlicePieces, FIRST)
            }
            StdIterator::Borrowing(
                Lender::ChunksExact | Lender::RChunks | Lender::RChunksExact,
            ) => (IterDebugRecord::SliceWindows, FIRST),
            StdIterator::StrPieces => (IterDebugRecord::StrPieces, NONE),
            // The characters it has left and the escape part way through.
            StdIterator::StrEscapeDebug => (IterDebugRecord::StrEscapeDebug, NONE),
            // What its `Display` writes, quoted.
            StdIterator::Borrowing(Lender::CharEscapeDebug) => {
                (IterDebugRecord::CharEscapeDebug, NONE)
            }
            StdIterator::CharEscapeDefault => (IterDebugRecord::CharEscapeDefault, NONE),
            StdIterator::CharEscapeUnicode => (IterDebugRecord::CharEscapeUnicode, NONE),
            StdIterator::StrEscapeDefault => (IterDebugRecord::StrEscapeDefault, NONE),
            StdIterator::StrEscapeUnicode => (IterDebugRecord::StrEscapeUnicode, NONE),
            StdIterator::EncodeUtf16 => (IterDebugRecord::EncodeUtf16, NONE),
            // The units' iterator it decodes.
            StdIterator::DecodeUtf16 => (IterDebugRecord::DecodeUtf16, FIRST),
            StdIterator::Utf8Chunks => (IterDebugRecord::Utf8Chunks, NONE),
            // Its pointer, and the slice of the target's `c_char` its marker names.
            StdIterator::CStrBytes if arguments.get(1) == Some(&Type::Int(IntType::U8)) => {
                (IterDebugRecord::CStrBytesUnsigned, NONE)
            }
            StdIterator::CStrBytes => (IterDebugRecord::CStrBytes, NONE),
            StdIterator::EscapeAscii => (IterDebugRecord::EscapeAscii, NONE),
            // The elements of the slice it has left.
            StdIterator::ChunkBy | StdIterator::ChunkByMut => (IterDebugRecord::ChunkBy, FIRST),
            StdIterator::OnceWith => (IterDebugRecord::OnceWith, NONE),
            StdIterator::RepeatWith => (IterDebugRecord::RepeatWith, NONE),
            // The driver refuses its `Debug`, which writes the slice's address.
            StdIterator::Borrowing(Lender::ChunksMut) => return None,
            // A path's iterators write what is left of the path: their namespace's own records.
            StdIterator::PathComponents | StdIterator::PathIter | StdIterator::PathAncestors => {
                return None;
            }
            // The environment's write what they have left: their namespace's own records.
            StdIterator::Args
            | StdIterator::ArgsOs
            | StdIterator::Vars
            | StdIterator::VarsOs
            | StdIterator::SplitPaths
            | StdIterator::ReadDir => return None,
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
        const ZIP_PARTS: Parts = Parts::At(&[0, 1]);
        // A `Zip` of two iterators Rust reads by position writes its name alone.
        let (record, nested) = match bound.trusted {
            TrustedCapability::Yes if matches!(bound.source, ProofSource::OpaqueZip) => {
                (IterDebugRecord::OpaqueZip, Parts::At(&[]))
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
        let parts: Vec<&Proof> = match nested {
            Parts::At(positions) => {
                let mut parts = Vec::with_capacity(positions.len());
                for index in positions {
                    let Some(proof) = bound.nested.get(*index) else {
                        self.error(
                            span,
                            "rydshift: an iterator's `Debug` without its nested proof",
                        );
                        return Some(None);
                    };
                    parts.push(proof);
                }
                parts
            }
            Parts::Debugs => bound
                .nested
                .iter()
                .filter(|proof| {
                    proof.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
                })
                .collect(),
        };
        // A hash map's drain is handed the keys' and the values' records, a hash set's its items'.
        let record = if record == IterDebugRecord::HashDrainListed && parts.len() == 2 {
            IterDebugRecord::HashDrainEntries
        } else {
            record
        };
        let mut records = Vec::with_capacity(parts.len());
        for proof in parts.iter().copied() {
            let Some(mut made) = self.fmt_record_for_bound(proof, span) else {
                return Some(None);
            };
            // An adapter holds a program's iterator as the runtime steps it, by its record: the
            // iterator's `Debug` writes the value the record steps.
            if matches!(
                proof.trait_ref.self_ty.peel_references(),
                Type::Parameter(_) | Type::Projection { .. } | Type::Adt(..)
            ) {
                made = self.js.call(
                    self.runtime_member(RuntimeValue::IterDebug, IterDebugRecord::Program.as_str()),
                    [made],
                );
            }
            if record == IterDebugRecord::AdaptiveZip {
                made = match proof.trusted {
                    TrustedCapability::Yes => self.js.object_with_spread(
                        made,
                        [("trustedRandomAccess".to_string(), self.js.bool(true))],
                    ),
                    TrustedCapability::No => self.js.object_with_spread(
                        made,
                        [("trustedRandomAccess".to_string(), self.js.bool(false))],
                    ),
                    TrustedCapability::Handed => made,
                };
            }
            records.push(made);
        }
        let member = self.runtime_member(RuntimeValue::IterDebug, record.as_str());
        let made = if matches!(nested, Parts::At([])) {
            member
        } else if record == IterDebugRecord::Flatten
            && let Type::Std(StdType::Iterated(StdIterator::Flatten), arguments) =
                bound.trait_ref.self_ty.peel_references()
            && let [item, source, ..] = arguments.as_slice()
        {
            // The records of what it flattens are each of the type it holds, whatever more
            // they write, as a vector's of a slice's elements too.
            self.js.call_typed(
                member,
                vec![self.compile_type(source), self.compile_type(item)],
                records,
            )
        } else if record.of_element()
            && let [element] = parts.as_slice()
        {
            // A record of the elements it holds is typed by the element, whatever more it writes,
            // as a vector's record of a slice's elements: the iterator's type is of the element.
            self.js.call_typed(
                member,
                vec![self.compile_type(&element.trait_ref.self_ty)],
                records,
            )
        } else {
            self.js.call(member, records)
        };
        Some(Some(if self.crossed_iterator(&bound.trait_ref.self_ty) {
            self.js.call(
                self.runtime_member(RuntimeValue::IterDebug, IterDebugRecord::Crossed.as_str()),
                [made],
            )
        } else {
            made
        }))
    }
}
