//! The `Debug` witnesses of the standard iterators Swift holds as the runtime's `Iter` superclass,
//! which write state of their own: the adapters that keep more than what they adapt, the
//! collections' iterators, the runs and windows of a slice, and a `char`'s escape. Each is the
//! runtime's witness of its class, read through `IterDebug`, which finds the class it is.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_type::{Drainer, Lender, Owner, StdIterator};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

/// The runtime's class `name`, of `arguments`.
pub(super) fn runtime_named(name: &str, arguments: Vec<SwiftType>) -> SwiftType {
    SwiftType::Named {
        path: vec![MODULE.to_owned(), name.to_owned()],
        arguments,
    }
}

impl SwiftCodegen<'_> {
    /// The proofs of `Debug` among `proof`'s nested ones, in order: the impl bounds traits of
    /// other kinds among them.
    fn debug_parts<'proof>(&self, proof: &'proof Proof) -> Vec<&'proof Proof> {
        proof
            .nested
            .iter()
            .filter(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
            })
            .collect()
    }

    /// The witness of the `Debug` part `index` of `proof`.
    fn debug_part(&self, proof: &Proof, index: usize, span: SpanId) -> Option<SwiftType> {
        let Some(part) = self.debug_parts(proof).get(index).copied() else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without the `Debug` its impl is bound by",
            );
            return None;
        };
        self.witness_type(part, span)
    }

    /// The `Debug` part `index` of `proof`, of an iterator Swift holds as the runtime's `Iter`:
    /// read through `IterDebug` of what it yields.
    fn iterator_part(&self, proof: &Proof, index: usize, span: SpanId) -> Option<SwiftType> {
        let Some(part) = self.debug_parts(proof).get(index).copied() else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without the `Debug` its impl is bound by",
            );
            return None;
        };
        let Some(item) = types::yielded(&part.trait_ref.self_ty) else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without its nested item type",
            );
            return None;
        };
        Some(runtime_type(
            Runtime::IterDebug,
            vec![
                self.swift_type(&item, Some(span))?,
                self.witness_type(part, span)?,
            ],
        ))
    }

    /// The `Debug` of `lent`, a `&mut` of what the `Debug` part `index` of `proof` writes: that
    /// part's where Swift holds the borrow as the object, and a `MutRef`'s of it otherwise.
    fn lent_debug(
        &self,
        lent: Option<&Type>,
        proof: &Proof,
        index: usize,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(Type::Reference {
            mutable: true,
            pointee,
        }) = lent
        else {
            self.error(
                span,
                "rydshift: a mutable iterator's `Debug` of an item it lends no `&mut` of",
            );
            return None;
        };
        let inner = self.debug_part(proof, index, span)?;
        if types::mutable_reference_is_object(pointee) {
            return Some(inner);
        }
        Some(
            runtime_type(Runtime::MutRef, vec![self.swift_type(pointee, Some(span))?])
                .member("Debug", vec![inner]),
        )
    }

    /// What `ty`, an iterator, yields, in Swift.
    fn yielded_type(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let Some(item) = types::yielded(ty) else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without its item type",
            );
            return None;
        };
        self.swift_type(&item, Some(span))
    }

    /// A map's pairs, as a list of tuples of its keys' and its values' `Debug`.
    pub(super) fn entries_debug(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        Some(runtime_named(
            "EntriesDebug",
            vec![
                self.debug_part(proof, 0, span)?,
                self.debug_part(proof, 1, span)?,
            ],
        ))
    }

    /// A map's keys or values, as a list.
    pub(super) fn listed_debug(&self, ty: &Type, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        Some(runtime_named(
            "ListedDebug",
            vec![
                self.yielded_type(ty, span)?,
                self.debug_part(proof, 0, span)?,
            ],
        ))
    }

    /// A map's `IntoKeys` or `IntoValues`: what its entries still hold of the half it gives.
    pub(super) fn half_debug(
        &self,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let (Some(key), Some(value)) = (arguments.first(), arguments.get(1)) else {
            self.error(
                span,
                "rydshift: a map's half without its key and value types",
            );
            return None;
        };
        let item = self.yielded_type(ty, span)?;
        let half = runtime_named(
            "MapHalf",
            vec![
                self.swift_type(key, Some(span))?,
                self.swift_type(value, Some(span))?,
                item.clone(),
            ],
        )
        .member("Debug", vec![self.debug_part(proof, 0, span)?]);
        Some(runtime_type(Runtime::IterDebug, vec![item, half]))
    }

    /// A search of text the runtime's class `name` is, which writes itself: a split, its whitespace
    /// filter, or the lines of text.
    pub(super) fn text_search_debug(
        &self,
        name: &str,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        Some(runtime_type(
            Runtime::IterDebug,
            vec![
                self.yielded_type(ty, span)?,
                runtime_named(name, Vec::new()).member("Debug", Vec::new()),
            ],
        ))
    }

    /// A slice's chunks or windows, the runtime's class `name`: what is left of the slice.
    pub(super) fn windows_debug(
        &self,
        name: &str,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(element) = arguments.first() else {
            self.error(span, "rydshift: a slice's windows without its element type");
            return None;
        };
        let windows = runtime_named(name, vec![self.swift_type(element, Some(span))?])
            .member("Debug", vec![self.debug_part(proof, 0, span)?]);
        Some(runtime_type(
            Runtime::IterDebug,
            vec![self.yielded_type(ty, span)?, windows],
        ))
    }

    /// The witness of the `Debug` of the standard iterator `kind` of `item`s that Swift holds as
    /// the runtime's `Iter`; `None` where `kind` is none of these.
    pub(super) fn stateful_debug(
        &self,
        kind: StdIterator,
        arguments: &[Type],
        item: &SwiftType,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let argument = |index: usize| {
            let Some(argument) = arguments.get(index) else {
                self.error(
                    span,
                    "rydshift: an iterator's `Debug` without the types it names",
                );
                return None;
            };
            self.swift_type(argument, Some(span))
        };
        // The runtime's witness of the class, read through `IterDebug` of the items.
        let erased = |witness: SwiftType| {
            Some(runtime_type(
                Runtime::IterDebug,
                vec![item.clone(), witness],
            ))
        };
        let elements = |member: &str| {
            erased(
                runtime_type(Runtime::Elements, vec![item.clone()])
                    .member(member, vec![self.debug_part(proof, 0, span)?]),
            )
        };
        let lent_elements = |member: &str| {
            erased(runtime_type(Runtime::Elements, vec![item.clone()]).member(
                member,
                vec![self.lent_debug(arguments.first(), proof, 0, span)?],
            ))
        };
        let windows = |name: &str| {
            erased(
                runtime_named(name, vec![self.lent_element(arguments, span)?])
                    .member("Debug", vec![self.debug_part(proof, 0, span)?]),
            )
        };
        let operation = |name: &str| {
            erased(
                runtime_named(name, vec![item.clone()])
                    .member("Debug", vec![self.debug_part(proof, 0, span)?]),
            )
        };
        let listed = |name: &str| {
            Some(runtime_named(
                name,
                vec![item.clone(), self.debug_part(proof, 0, span)?],
            ))
        };
        match kind {
            StdIterator::SlicePieces | StdIterator::SlicePiecesMut => erased(
                runtime_named(
                    "SlicePieces",
                    vec![self.lent_element(arguments, span)?, item.clone()],
                )
                .member("Debug", vec![self.debug_part(proof, 0, span)?]),
            ),
            StdIterator::Borrowing(Lender::ChunksExact) => windows("ChunksExact"),
            StdIterator::Borrowing(Lender::RChunks) => windows("RChunks"),
            StdIterator::Borrowing(Lender::RChunksExact) => windows("RChunksExact"),
            StdIterator::Cycle => erased(
                runtime_named("CycleIter", vec![item.clone()])
                    .member("Debug", vec![self.iterator_part(proof, 0, span)?]),
            ),
            StdIterator::MapWhile => erased(
                runtime_named("MapWhileIter", vec![argument(1)?, item.clone()])
                    .member("Debug", vec![self.iterator_part(proof, 0, span)?]),
            ),
            StdIterator::Scan => erased(
                runtime_named("ScanIter", vec![argument(1)?, argument(2)?, item.clone()]).member(
                    "Debug",
                    vec![
                        self.iterator_part(proof, 0, span)?,
                        self.debug_part(proof, 1, span)?,
                    ],
                ),
            ),
            StdIterator::FromFn => {
                erased(runtime_named("FromFn", vec![item.clone()]).member("Debug", Vec::new()))
            }
            StdIterator::Successors => erased(
                runtime_named("Successors", vec![item.clone()])
                    .member("Debug", vec![self.debug_part(proof, 0, span)?]),
            ),
            StdIterator::Flatten => erased(
                runtime_named("FlattenIter", vec![argument(1)?, item.clone()]).member(
                    "Debug",
                    vec![
                        self.iterator_part(proof, 0, span)?,
                        self.iterator_part(proof, 1, span)?,
                    ],
                ),
            ),
            StdIterator::FlatMap => erased(
                runtime_named("FlattenIter", vec![argument(2)?, item.clone()]).member(
                    "FlatMapDebug",
                    vec![
                        argument(1)?,
                        self.iterator_part(proof, 0, span)?,
                        self.iterator_part(proof, 1, span)?,
                    ],
                ),
            ),
            StdIterator::Owning(Owner::Result) => elements("ResultIntoIterDebug"),
            StdIterator::Borrowing(Lender::Result) => elements("ResultIterDebug"),
            // A deque's iterator writes what each of its slices' iterators has left; a heap's and
            // the owning ones write their elements as a slice's and a vector's do.
            StdIterator::Borrowing(Lender::VecDeque) => elements("DequeIterDebug"),
            // A list's iterators write what they have left as a list, the borrowing ones then how
            // much.
            StdIterator::Borrowing(Lender::LinkedList) => elements("ListIterDebug"),
            // A list's `IntoIter` is held as the runtime's elements themselves, read as they are.
            StdIterator::Owning(Owner::LinkedList) => Some(
                runtime_type(Runtime::Elements, vec![item.clone()])
                    .member("ListIntoIterDebug", vec![self.debug_part(proof, 0, span)?]),
            ),
            StdIterator::Borrowing(Lender::BinaryHeap) => elements("SliceIterDebug"),
            StdIterator::Owning(Owner::VecDeque | Owner::BinaryHeap) => {
                elements("VecIntoIterDebug")
            }
            StdIterator::Borrowing(Lender::HashSet) => listed("ListedDebug"),
            StdIterator::Borrowing(Lender::BTreeSet) => listed("TupleListedDebug"),
            StdIterator::BTreeSetRange => listed("SetRangeDebug"),
            StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference => listed("HashSetOperationDebug"),
            // A hash map's drain is handed its keys' and its values' `Debug`, a hash set's its items'.
            StdIterator::HashDrain if self.debug_parts(proof).len() == 2 => {
                self.entries_debug(proof, span)
            }
            StdIterator::HashDrain => listed("ListedDebug"),
            StdIterator::BTreeSetDifference => operation("SetDifference"),
            StdIterator::BTreeSetIntersection => operation("SetIntersection"),
            StdIterator::BTreeSetUnion => operation("SetUnion"),
            StdIterator::BTreeSetSymmetricDifference => operation("SetSymmetricDifference"),
            // Match indices write their class's; the other pieces the IR names alike each the
            // runtime's class it is.
            StdIterator::StrPieces if matches!(arguments.first(), Some(Type::Tuple(_))) => {
                erased(runtime_named("StrMatchIndices", Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::StrPieces => Some(runtime_named("StrPiecesDebug", Vec::new())),
            StdIterator::StrEscapeDebug => erased(
                runtime_type(Runtime::StrEscapeDebug, Vec::new()).member("Debug", Vec::new()),
            ),
            StdIterator::Borrowing(Lender::CharEscapeDebug) => {
                erased(runtime_named("CharEscapeDebug", Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::CharEscapeDefault | StdIterator::CharEscapeUnicode => {
                erased(runtime_type(Runtime::CharEscape, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::StrEscapeDefault | StdIterator::StrEscapeUnicode => {
                erased(runtime_type(Runtime::StrEscape, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::EncodeUtf16 => {
                erased(runtime_named("EncodeUtf16", Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::EscapeAscii => {
                erased(runtime_type(Runtime::EscapeAscii, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::AsciiEscapeDefault => {
                erased(runtime_type(Runtime::AsciiEscape, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::Utf8Chunks => {
                erased(runtime_named("Utf8Chunks", Vec::new()).member("Debug", Vec::new()))
            }
            // Its marker names the slice of the target's `c_char` it points into.
            StdIterator::CStrBytes => {
                let marked = if arguments.get(1) == Some(&Type::Int(IntType::U8)) {
                    "UnsignedChars"
                } else {
                    "SignedChars"
                };
                let marker = runtime_named("CStrBytes", Vec::new()).member(marked, Vec::new());
                erased(runtime_named("CStrBytes", Vec::new()).member("Debug", vec![marker]))
            }
            // `DecodeUtf16<I>` derives its `Debug`, bound by the units' iterator's.
            StdIterator::DecodeUtf16 => erased(
                runtime_named("DecodeUtf16", Vec::new())
                    .member("Debug", vec![self.iterator_part(proof, 0, span)?]),
            ),
            StdIterator::ChunkBy | StdIterator::ChunkByMut => erased(
                runtime_named(
                    "ChunkBy",
                    vec![self.lent_element(arguments, span)?, item.clone()],
                )
                .member("Debug", vec![self.debug_part(proof, 0, span)?]),
            ),
            StdIterator::OnceWith => {
                erased(runtime_named("OnceWith", vec![item.clone()]).member("Debug", Vec::new()))
            }
            StdIterator::RepeatWith => {
                erased(runtime_named("RepeatWith", vec![item.clone()]).member("Debug", Vec::new()))
            }
            // A path's iterators are classes of their own, which write what is left of the path.
            StdIterator::PathComponents => {
                Some(runtime_type(Runtime::PathComponents, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::PathIter => {
                Some(runtime_type(Runtime::PathIter, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::PathAncestors => {
                Some(runtime_type(Runtime::PathAncestors, Vec::new()).member("Debug", Vec::new()))
            }
            // The environment's iterators are classes of their own, which write what is left.
            StdIterator::Args => {
                Some(runtime_type(Runtime::EnvArgs, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::ArgsOs => {
                Some(runtime_type(Runtime::EnvArgsOs, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::Vars => {
                Some(runtime_type(Runtime::EnvVars, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::VarsOs => {
                Some(runtime_type(Runtime::EnvVarsOs, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::SplitPaths => {
                Some(runtime_type(Runtime::SplitPaths, Vec::new()).member("Debug", Vec::new()))
            }
            StdIterator::ReadDir => {
                Some(runtime_type(Runtime::FsReadDir, Vec::new()).member("Debug", Vec::new()))
            }
            // What lends mutably writes what each place it lends holds.
            StdIterator::Borrowing(Lender::OptionMut) => lent_elements("OptionIterMutDebug"),
            StdIterator::Borrowing(Lender::ResultMut) => lent_elements("ResultIterMutDebug"),
            StdIterator::Borrowing(Lender::VecDequeMut) => lent_elements("DequeIterMutDebug"),
            StdIterator::Borrowing(Lender::LinkedListMut) => lent_elements("ListIterMutDebug"),
            StdIterator::Borrowing(Lender::MapValuesMut) => Some(runtime_named(
                "ListedDebug",
                vec![
                    item.clone(),
                    self.lent_debug(arguments.first(), proof, 0, span)?,
                ],
            )),
            StdIterator::Borrowing(Lender::MapMut | Lender::BTreeMapRangeMut) => {
                let value = match arguments.first() {
                    Some(Type::Tuple(parts)) => parts.get(1),
                    Some(_) | None => None,
                };
                Some(runtime_named(
                    "EntriesDebug",
                    vec![
                        self.debug_part(proof, 0, span)?,
                        self.lent_debug(value, proof, 1, span)?,
                    ],
                ))
            }
            StdIterator::Owning(Owner::BTreeSet) => listed("SetIntoIterDebug"),
            StdIterator::Owning(Owner::HashSet) => listed("ListedDebug"),
            StdIterator::Draining(Drainer::Vec) => elements("VecDrainDebug"),
            StdIterator::Draining(Drainer::BinaryHeap) => elements("HeapDrainDebug"),
            StdIterator::Draining(Drainer::String) => {
                erased(runtime_type(Runtime::Chars, Vec::new()).member("DrainDebug", Vec::new()))
            }
            StdIterator::Draining(Drainer::VecDeque) => {
                erased(runtime_named("DequeDrain", vec![item.clone()]).member("Debug", Vec::new()))
            }
            StdIterator::Chain
            | StdIterator::Cloned
            | StdIterator::Copied
            | StdIterator::Enumerate
            | StdIterator::Filter
            | StdIterator::FilterMap
            | StdIterator::Fuse
            | StdIterator::Inspect
            | StdIterator::Map
            | StdIterator::Rev
            | StdIterator::Skip
            | StdIterator::SkipWhile
            | StdIterator::StepBy
            | StdIterator::Take
            | StdIterator::TakeWhile
            | StdIterator::Zip
            | StdIterator::Empty
            | StdIterator::Once
            | StdIterator::Repeat
            | StdIterator::RepeatN
            | StdIterator::Owning(Owner::Vec | Owner::Array | Owner::Option)
            | StdIterator::Borrowing(Lender::ChunksMut)
            | StdIterator::IoBytes
            | StdIterator::IoLines
            | StdIterator::IoSplit => None,
        }
    }
}
