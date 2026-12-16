//! The witnesses of `Clone` of the standard library's iterators the runtime holds as classes of
//! its own, given the proofs of what each impl's bounds clone.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::iterator_type::{Lender, Owner, StdIterator};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Cloning, Type};

use super::super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The element of the slice an iterator of a slice's runs lends, its item, the first of its
    /// arguments.
    pub(in crate::witnesses) fn lent_element(
        &self,
        arguments: &[Type],
        span: SpanId,
    ) -> Option<SwiftType> {
        match arguments.first().map(Type::peel_references) {
            Some(Type::Slice(element)) => self.swift_type(element, Some(span)),
            Some(
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Host(_),
            )
            | None => {
                self.error(span, "rydshift: runs of a slice that lend no slice");
                None
            }
        }
    }

    /// The witness of `Clone` of the class the standard iterator `kind` of `item`s is, given the
    /// proofs of what its impl's bounds clone.
    pub(super) fn iterated_clone(
        &self,
        kind: StdIterator,
        arguments: &[Type],
        item: SwiftType,
        parts: &[&Proof],
        span: SpanId,
    ) -> Option<SwiftType> {
        let mismatched = || {
            self.error(
                span,
                "rydshift: a standard iterator's clone is not handed what the runtime clones it with",
            );
        };
        if parts.len() != kind.clone_parts().len() {
            mismatched();
            return None;
        }
        let part = |index: usize| {
            let found = parts.get(index).copied();
            if found.is_none() {
                mismatched();
            }
            found
        };
        // An iterator it adapts, held as an `Iter` of its items.
        let held = |index: usize| self.held_iterator_clone(part(index)?, span);
        // A value it holds, cloned by its own impl.
        let value = |index: usize| self.witness_type(part(index)?, span);
        // What an iterator it adapts gives, which its class is generic at.
        let source = |index: usize| self.iterated(&part(index)?.trait_ref.self_ty, span);
        // The runtime shares a closure with no remade captures and clones an `Owning` otherwise,
        // as the adapter holds what made it, whatever type parameter or reference names it.
        let callable = |index: usize| -> Option<()> {
            match &part(index)?.trait_ref.self_ty {
                Type::Function {
                    cloning: Cloning::Shares | Cloning::Remakes,
                    ..
                }
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Reference { .. }
                | Type::RawPointer { .. } => Some(()),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Host(_) => {
                    self.error(
                        span,
                        "rydshift: a standard adapter's closure is of a type no closure is",
                    );
                    None
                }
            }
        };
        let class = |runtime: Runtime, arguments: Vec<SwiftType>, witnesses: Vec<SwiftType>| {
            Some(runtime_type(runtime, arguments).member("Clone", witnesses))
        };
        let named = |name: &str, arguments: Vec<SwiftType>| SwiftType::Named {
            path: vec![MODULE.to_owned(), name.to_owned()],
            arguments,
        };
        match kind {
            StdIterator::Zip => class(
                Runtime::ZipIter,
                vec![source(0)?, source(1)?],
                vec![held(0)?, held(1)?],
            ),
            StdIterator::Chain => class(Runtime::ChainIter, vec![item], vec![held(0)?, held(1)?]),
            StdIterator::Take => class(Runtime::TakeIter, vec![item], vec![held(0)?]),
            StdIterator::Skip => class(Runtime::SkipIter, vec![item], vec![held(0)?]),
            StdIterator::Rev => class(Runtime::RevIter, vec![item], vec![held(0)?]),
            StdIterator::Fuse => class(Runtime::FuseIter, vec![item], vec![held(0)?]),
            StdIterator::StepBy => class(Runtime::StepByIter, vec![item], vec![held(0)?]),
            StdIterator::Cycle => class(Runtime::CycleIter, vec![item], vec![held(0)?]),
            StdIterator::Enumerate => {
                class(Runtime::EnumerateIter, vec![source(0)?], vec![held(0)?])
            }
            StdIterator::Copied => class(Runtime::CopiedIter, vec![item], vec![held(0)?]),
            StdIterator::Cloned => class(Runtime::ClonedIter, vec![item], vec![held(0)?]),
            StdIterator::Map => {
                callable(1)?;
                class(Runtime::MapIter, vec![source(0)?, item], vec![held(0)?])
            }
            StdIterator::FilterMap => {
                callable(1)?;
                class(
                    Runtime::FilterMapIter,
                    vec![source(0)?, item],
                    vec![held(0)?],
                )
            }
            StdIterator::MapWhile => {
                callable(1)?;
                class(
                    Runtime::MapWhileIter,
                    vec![source(0)?, item],
                    vec![held(0)?],
                )
            }
            StdIterator::Filter => {
                callable(1)?;
                class(Runtime::FilterIter, vec![item], vec![held(0)?])
            }
            StdIterator::Inspect => {
                callable(1)?;
                class(Runtime::InspectIter, vec![item], vec![held(0)?])
            }
            StdIterator::TakeWhile => {
                callable(1)?;
                class(Runtime::TakeWhileIter, vec![item], vec![held(0)?])
            }
            StdIterator::SkipWhile => {
                callable(1)?;
                class(Runtime::SkipWhileIter, vec![item], vec![held(0)?])
            }
            // What gives up its elements clones each it has left, at the site of the clone of
            // what it was made of.
            StdIterator::Owning(Owner::Vec) => Some(
                runtime_type(Runtime::Elements, vec![item]).member("VecCloneEach", vec![value(0)?]),
            ),
            StdIterator::Owning(Owner::Array) => Some(
                runtime_type(Runtime::Elements, vec![item])
                    .member("ArrayCloneEach", vec![value(0)?]),
            ),
            // `result::IntoIter` holds an `Option` of the `Ok` value, which its clone clones.
            StdIterator::Owning(Owner::Option | Owner::Result) | StdIterator::Once => Some(
                runtime_type(Runtime::Elements, vec![item])
                    .member("OptionCloneEach", vec![value(0)?]),
            ),
            // A deque's and a list's `IntoIter` clone each element they have left as their
            // collection's clone does, by its cloned iterator.
            StdIterator::Owning(Owner::VecDeque | Owner::LinkedList) => Some(
                runtime_type(Runtime::Elements, vec![item])
                    .member("VecDequeCloneEach", vec![value(0)?]),
            ),
            StdIterator::Empty => {
                Some(runtime_type(Runtime::Elements, vec![item]).member("Clone", Vec::new()))
            }
            StdIterator::Repeat => class(Runtime::Repeat, vec![item], vec![value(0)?]),
            StdIterator::RepeatN => class(Runtime::RepeatN, vec![item], vec![value(0)?]),
            StdIterator::Flatten => class(
                Runtime::FlattenIter,
                vec![source(0)?, item],
                vec![held(0)?, held(1)?],
            ),
            // The source of a `flat_map` is what it adapts mapped by its closure, which gives
            // what each inner iterator is made of.
            StdIterator::FlatMap => {
                callable(1)?;
                let mapped = self.swift_type(&part(2)?.trait_ref.self_ty, Some(span))?;
                let map = runtime_type(Runtime::MapIter, vec![source(0)?, mapped.clone()])
                    .member("Clone", vec![held(0)?]);
                class(
                    Runtime::FlattenIter,
                    vec![mapped.clone(), item],
                    vec![
                        runtime_type(Runtime::IterClone, vec![mapped, map]),
                        held(3)?,
                    ],
                )
            }
            StdIterator::FromFn => {
                callable(0)?;
                class(Runtime::FromFn, vec![item], Vec::new())
            }
            StdIterator::Successors => {
                callable(1)?;
                class(Runtime::Successors, vec![item], vec![value(0)?])
            }
            // The state a scan holds is cloned by its own impl.
            StdIterator::Scan => {
                callable(2)?;
                let state = self.swift_type(&part(1)?.trait_ref.self_ty, Some(span))?;
                class(
                    Runtime::ScanIter,
                    vec![source(0)?, state, item],
                    vec![held(0)?, value(1)?],
                )
            }
            // A `char`'s escape and a string's are the runtime's classes, which clone what they
            // have left.
            StdIterator::Borrowing(Lender::CharEscapeDebug) => {
                Some(runtime_type(Runtime::CharEscapeDebug, Vec::new()).member("Clone", Vec::new()))
            }
            StdIterator::StrEscapeDebug => {
                Some(runtime_type(Runtime::StrEscapeDebug, Vec::new()).member("Clone", Vec::new()))
            }
            // A heap's `IntoIter` is its vector's, which clones each element it has left.
            StdIterator::Owning(Owner::BinaryHeap) => Some(
                runtime_type(Runtime::Elements, vec![item]).member("VecCloneEach", vec![value(0)?]),
            ),
            // A deque's and a heap's borrows are lent again, as are a tree's and a hash set's
            // listed snapshots, at the same position.
            StdIterator::Borrowing(Lender::VecDeque | Lender::BinaryHeap | Lender::LinkedList) => {
                Some(runtime_type(Runtime::Elements, vec![item]).member("Clone", Vec::new()))
            }
            StdIterator::Borrowing(Lender::BTreeSet | Lender::HashSet)
            | StdIterator::BTreeSetRange => Some(
                SwiftType::Named {
                    path: vec![MODULE.to_owned(), "Listed".to_owned()],
                    arguments: vec![item],
                }
                .member("Clone", Vec::new()),
            ),
            StdIterator::Borrowing(Lender::Result) => {
                Some(runtime_type(Runtime::Elements, vec![item]).member("Clone", Vec::new()))
            }
            StdIterator::Borrowing(Lender::ChunksExact) => Some(
                named("ChunksExact", vec![self.lent_element(arguments, span)?])
                    .member("Clone", Vec::new()),
            ),
            StdIterator::Borrowing(Lender::RChunks) => Some(
                named("RChunks", vec![self.lent_element(arguments, span)?])
                    .member("Clone", Vec::new()),
            ),
            StdIterator::Borrowing(Lender::RChunksExact) => Some(
                named("RChunksExact", vec![self.lent_element(arguments, span)?])
                    .member("Clone", Vec::new()),
            ),
            StdIterator::SlicePieces => {
                callable(0)?;
                Some(
                    named(
                        "SlicePieces",
                        vec![self.lent_element(arguments, span)?, item],
                    )
                    .member("Clone", Vec::new()),
                )
            }
            // Rust gives what lends windows to change in place no `Clone`.
            StdIterator::Borrowing(Lender::ChunksMut)
            | StdIterator::SlicePiecesMut
            | StdIterator::ChunkByMut => {
                self.error(
                    span,
                    "rydshift: a clone of what lends a slice's windows to change, which has none",
                );
                None
            }
            // Rust gives what an `extract_if` makes no `Clone`.
            StdIterator::Extracting(_) => {
                self.error(
                    span,
                    "rydshift: a clone of what an `extract_if` makes, which has none",
                );
                None
            }
            // Rust gives a reader's iterators no `Clone`.
            StdIterator::IoBytes | StdIterator::IoLines | StdIterator::IoSplit => {
                self.error(
                    span,
                    "rydshift: a clone of an iterator of a reader, which has none",
                );
                None
            }
            // Rust gives the environment's iterators no `Clone`.
            StdIterator::Args
            | StdIterator::ArgsOs
            | StdIterator::Vars
            | StdIterator::VarsOs
            | StdIterator::SplitPaths => {
                self.error(
                    span,
                    "rydshift: a clone of an iterator of the environment, which has none",
                );
                None
            }
            StdIterator::ReadDir | StdIterator::CommandArgs | StdIterator::CommandEnvs => {
                self.error(
                    span,
                    "rydshift: a clone of an iterator the standard library makes none of",
                );
                None
            }
            // Match indices are their class's; the other pieces the IR names alike are each
            // cloned by the runtime's class it is.
            StdIterator::StrPieces if matches!(arguments.first(), Some(Type::Tuple(_))) => {
                Some(named("StrMatchIndices", Vec::new()).member("Clone", Vec::new()))
            }
            StdIterator::StrPieces => Some(named("StrPiecesClone", Vec::new())),
            StdIterator::HashSetDifference | StdIterator::HashSetIntersection => {
                let listed = named("Listed", vec![item.clone()]).member("Clone", Vec::new());
                let source = runtime_type(Runtime::IterClone, vec![item.clone(), listed]);
                class(Runtime::FilterIter, vec![item], vec![source])
            }
            StdIterator::HashSetUnion | StdIterator::HashSetSymmetricDifference => {
                let part = named("HashSetPartClone", vec![item.clone()]);
                class(Runtime::ChainIter, vec![item], vec![part.clone(), part])
            }
            StdIterator::BTreeSetDifference => {
                Some(named("SetDifference", vec![item]).member("Clone", Vec::new()))
            }
            StdIterator::BTreeSetIntersection => {
                Some(named("SetIntersection", vec![item]).member("Clone", Vec::new()))
            }
            StdIterator::BTreeSetUnion => {
                Some(named("SetUnion", vec![item]).member("Clone", Vec::new()))
            }
            StdIterator::BTreeSetSymmetricDifference => {
                Some(named("SetSymmetricDifference", vec![item]).member("Clone", Vec::new()))
            }
            // Rust's `hash_map::Drain` has no `Clone`.
            StdIterator::HashDrain => {
                self.error(
                    span,
                    "rydshift: a clone of a hash map's drain, which has none",
                );
                None
            }
            // Rust gives what lends mutably, the drains and what a set gives up by value no
            // `Clone`.
            StdIterator::Borrowing(
                Lender::OptionMut
                | Lender::ResultMut
                | Lender::VecDequeMut
                | Lender::MapMut
                | Lender::MapValuesMut
                | Lender::BTreeMapRangeMut
                | Lender::LinkedListMut,
            )
            | StdIterator::Owning(Owner::BTreeSet | Owner::HashSet)
            | StdIterator::Draining(_) => {
                self.error(
                    span,
                    "rydshift: a clone of what lends mutably, drains or gives up a set by value, which has none",
                );
                None
            }
            // What escapes, encodes or cuts text or bytes clones where it is.
            StdIterator::EncodeUtf16 => {
                Some(named("EncodeUtf16", Vec::new()).member("Clone", Vec::new()))
            }
            StdIterator::CharEscapeDefault | StdIterator::CharEscapeUnicode => {
                class(Runtime::CharEscape, Vec::new(), Vec::new())
            }
            StdIterator::StrEscapeDefault | StdIterator::StrEscapeUnicode => {
                class(Runtime::StrEscape, Vec::new(), Vec::new())
            }
            StdIterator::EscapeAscii => class(Runtime::EscapeAscii, Vec::new(), Vec::new()),
            StdIterator::AsciiEscapeDefault => class(Runtime::AsciiEscape, Vec::new(), Vec::new()),
            StdIterator::Utf8Chunks => {
                Some(named("Utf8Chunks", Vec::new()).member("Clone", Vec::new()))
            }
            StdIterator::CStrBytes => {
                Some(named("CStrBytes", Vec::new()).member("Clone", Vec::new()))
            }
            StdIterator::DecodeUtf16 => {
                Some(named("DecodeUtf16", Vec::new()).member("Clone", vec![held(0)?]))
            }
            StdIterator::ChunkBy => {
                callable(0)?;
                Some(
                    named("ChunkBy", vec![self.lent_element(arguments, span)?, item])
                        .member("Clone", Vec::new()),
                )
            }
            StdIterator::OnceWith => {
                callable(0)?;
                class(Runtime::OnceWith, vec![item], Vec::new())
            }
            StdIterator::RepeatWith => {
                callable(0)?;
                class(Runtime::RepeatWith, vec![item], Vec::new())
            }
            StdIterator::PathComponents => class(Runtime::PathComponents, Vec::new(), Vec::new()),
            StdIterator::PathIter => class(Runtime::PathIter, Vec::new(), Vec::new()),
            StdIterator::PathAncestors => class(Runtime::PathAncestors, Vec::new(), Vec::new()),
        }
    }
}
