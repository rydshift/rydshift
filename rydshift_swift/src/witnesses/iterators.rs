//! The witnesses of `Clone` of the standard library's iterators: the runtime's, of the class
//! each iterator's Rust type makes it, at the witnesses of what the bounds of its impl clone
//! (`StdIterator::clone_parts`). Swift holds most of them as an `Iter` of their items, which the
//! runtime's `IterClone` narrows to the class it is; one of the crate's, or one a bound hands in,
//! that an adapter holds is cloned by its own impl, through the runtime's `SteppedClone`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::iterator_type::{Lender, Owner, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Cloning, StdAssociatedType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

impl SwiftCodegen<'_> {
    /// The witness of `Clone` of the standard iterator `ty`, whose nested proofs `proof` holds,
    /// of the value Swift holds it as.
    pub(super) fn iterator_clone_witness(
        &self,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let class = self.class_clone(ty, proof, span)?;
        let item = self.iterated(ty, span)?;
        Some(
            if self.swift_type(ty, Some(span))? == Runtime::Iter.ty(vec![item.clone()]) {
                runtime_type(Runtime::IterClone, vec![item, class])
            } else {
                class
            },
        )
    }

    /// The witness of `Clone` of the iterator `proof` is of, as a standard adapter holds it: an
    /// `Iter` of its items.
    pub(crate) fn held_iterator_clone(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let item = self.iterated(&proof.trait_ref.self_ty, span)?;
        self.held_clone_of(proof, item, span)
    }

    /// The witness of `Clone` of the iterator `proof` is of, which gives `item`s, as a standard
    /// adapter holds it: one of the crate's, or one a bound hands in, is its value cloned by the
    /// impl `proof` selects, held as the original is.
    pub(crate) fn held_clone_of(
        &self,
        proof: &Proof,
        item: SwiftType,
        span: SpanId,
    ) -> Option<SwiftType> {
        let ty = &proof.trait_ref.self_ty;
        if types::yielded(ty).is_none() {
            return Some(runtime_type(
                Runtime::SteppedClone,
                vec![item, self.witness_type(proof, span)?],
            ));
        }
        let class = self.class_clone(ty, proof, span)?;
        Some(runtime_type(Runtime::IterClone, vec![item, class]))
    }

    /// What the iterator `ty` gives, as Swift holds it: a standard iterator, one of the crate's
    /// whose impl of `Iterator` is not generic, or one whose `Item` the code holds as a
    /// parameter of its type's or a bound proves.
    fn iterated(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        if let Some(item) = types::yielded(ty).or_else(|| self.program_item(ty)) {
            return self.swift_type(&item, Some(span));
        }
        let projection = Type::Projection {
            trait_ref: Box::new(TraitRef {
                trait_id: TraitId::Std(StdTrait::Iterator),
                self_ty: ty.clone(),
                arguments: Vec::new(),
            }),
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
        };
        match self
            .held_projection(&projection)
            .or_else(|| self.proven_projection_type(&projection))
        {
            Some(item) => Some(item),
            None => self.unsupported(
                Some(span),
                "a clone of an iterator of the crate's, or of one a bound hands in, that the standard library holds",
            ),
        }
    }

    /// What the crate's impl of `Iterator` for exactly `ty` gives, where it is not generic.
    pub(super) fn program_item(&self, ty: &Type) -> Option<Type> {
        let implementation = self
            .context
            .index
            .impl_of(TraitId::Std(StdTrait::Iterator), ty)
            .filter(|implementation| implementation.generics.params.is_empty())?;
        implementation
            .associated_types
            .iter()
            .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Item))
            .map(|associated| associated.ty.clone())
    }

    /// The witness of `Clone` of the runtime's class the standard iterator `ty` is.
    fn class_clone(&self, ty: &Type, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let item = self.iterated(ty, span)?;
        let parts: Vec<&Proof> = proof
            .nested
            .iter()
            .filter(|part| part.trait_ref.trait_id == TraitId::Std(StdTrait::Clone))
            .collect();
        if let Type::Std(StdType::Iterated(kind), arguments) = ty {
            return self.iterated_clone(*kind, arguments, item, &parts, span);
        }
        if matches!(ty, Type::Std(StdType::Peekable, _)) {
            let (Some(source), Some(peeked)) = (parts.first(), parts.get(1)) else {
                self.error(
                    span,
                    "rydshift: a standard iterator's clone is not handed what the runtime clones it with",
                );
                return None;
            };
            return Some(runtime_type(Runtime::Peekable, vec![item]).member(
                "Clone",
                vec![
                    self.held_iterator_clone(source, span)?,
                    self.witness_type(peeked, span)?,
                ],
            ));
        }
        // What a slice's iterator, a text's bytes and a `char`'s case mapping hold is lent again.
        if matches!(
            ty,
            Type::Std(
                StdType::SliceIter
                    | StdType::Bytes
                    | StdType::CharToLowercase
                    | StdType::CharToUppercase,
                _
            )
        ) {
            return Some(runtime_type(Runtime::Elements, vec![item]).member("Clone", Vec::new()));
        }
        if matches!(ty, Type::Std(StdType::Chars, _)) {
            return Some(runtime_type(Runtime::Chars, Vec::new()).member("Clone", Vec::new()));
        }
        if matches!(ty, Type::Std(StdType::CharIndices, _)) {
            return Some(
                runtime_type(Runtime::CharIndices, Vec::new()).member("Clone", Vec::new()),
            );
        }
        // A split clones its pattern's searcher, which shares a closure it searches by.
        if matches!(ty, Type::Std(StdType::StrSplit, _)) {
            return Some(runtime_type(Runtime::StrSplit, Vec::new()).member("Clone", Vec::new()));
        }
        if matches!(ty, Type::Std(StdType::SplitWhitespace, _)) {
            return Some(
                runtime_type(Runtime::SplitWhitespace, Vec::new()).member("Clone", Vec::new()),
            );
        }
        // A tree range and a borrowed hash iterator are listed snapshots, lent again at the
        // same position.
        if matches!(
            ty,
            Type::Std(StdType::BTreeMapRange | StdType::HashMapIter, _)
        ) {
            return Some(
                SwiftType::Named {
                    path: vec![MODULE.to_owned(), "Listed".to_owned()],
                    arguments: vec![item],
                }
                .member("Clone", Vec::new()),
            );
        }
        // What a slice's runs hold of it is lent again.
        if let Type::Std(kind @ (StdType::Windows | StdType::Chunks), arguments) = ty
            && let Some(element) = arguments.first()
        {
            let runtime = if *kind == StdType::Windows {
                Runtime::Windows
            } else {
                Runtime::Chunks
            };
            return Some(
                runtime_type(runtime, vec![self.swift_type(element, Some(span))?])
                    .member("Clone", Vec::new()),
            );
        }
        // A range is its own iterator.
        if matches!(
            ty,
            Type::Std(
                StdType::Range | StdType::RangeInclusive | StdType::RangeFrom,
                _
            )
        ) {
            return Some(self.swift_type(ty, Some(span))?.member("Clone", Vec::new()));
        }
        self.unsupported(
            Some(span),
            "a clone of this iterator of the standard library's",
        )
    }

    /// The witness of `Clone` of the class the standard iterator `kind` of `item`s is, given the
    /// proofs of what its impl's bounds clone.
    fn iterated_clone(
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
        // The runtime shares a closure with no remade captures and clones an `Owning` otherwise.
        let callable = |index: usize| -> Option<()> {
            match &part(index)?.trait_ref.self_ty {
                Type::Function {
                    cloning: Cloning::Shares | Cloning::Remakes,
                    ..
                } => Some(()),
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
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Host(_) => self.unsupported(
                    Some(span),
                    "a clone of a closure that holds values a clone copies",
                ),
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
            StdIterator::Owning(Owner::VecDeque) => Some(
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
            StdIterator::Borrowing(Lender::VecDeque | Lender::BinaryHeap) => {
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
            StdIterator::Borrowing(Lender::ChunksExact) => {
                let element = match arguments.first().map(Type::peel_references) {
                    Some(Type::Slice(element)) => self.swift_type(element, Some(span))?,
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
                        | Type::Tuple(_)
                        | Type::Array { .. }
                        | Type::Function { .. }
                        | Type::TraitObject(_)
                        | Type::Adt(..)
                        | Type::Std(..)
                        | Type::Host(_),
                    )
                    | None => return self.unsupported(Some(span), "a clone of this iterator"),
                };
                Some(named("ChunksExact", vec![element]).member("Clone", Vec::new()))
            }
            StdIterator::StrPieces => {
                let name = if matches!(arguments.first(), Some(Type::Tuple(_))) {
                    "StrMatchIndices"
                } else {
                    "StrMatches"
                };
                Some(named(name, Vec::new()).member("Clone", Vec::new()))
            }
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
            StdIterator::HashDrain => self.unsupported(
                Some(span),
                "a clone of this iterator of the standard library's",
            ),
        }
    }
}
