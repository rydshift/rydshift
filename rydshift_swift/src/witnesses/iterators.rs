//! The witnesses of `Clone` of the standard library's iterators: the runtime's, of the class
//! each iterator's Rust type makes it, at the witnesses of what the bounds of its impl clone
//! (`StdIterator::clone_parts`). Swift holds most of them as an `Iter` of their items, which the
//! runtime's `IterClone` narrows to the class it is; one of the crate's, or one a bound hands in,
//! that an adapter holds is cloned by its own impl, through the runtime's `SteppedClone`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

mod clones;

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
        if types::iterators::yielded(ty).is_none() {
            return Some(runtime_type(
                Runtime::SteppedClone,
                vec![item, self.witness_type(proof, span)?],
            ));
        }
        let class = self.class_clone(ty, proof, span)?;
        Some(runtime_type(Runtime::IterClone, vec![item, class]))
    }

    /// What the iterator `ty` gives, as Swift holds it: a standard iterator, one of the crate's
    /// at the arguments its type puts in its impl of `Iterator`, or one whose `Item` the code
    /// holds as a parameter of its type's or a bound proves.
    fn iterated(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        if let Some(item) =
            types::iterators::yielded(ty).or_else(|| self.context.index.iterator_item(ty))
        {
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
                    | StdType::OptionIter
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
        // A text's lines are the split they map.
        if matches!(ty, Type::Std(StdType::Lines, _)) {
            return Some(
                SwiftType::Named {
                    path: vec![MODULE.to_owned(), "StrLines".to_owned()],
                    arguments: Vec::new(),
                }
                .member("Clone", Vec::new()),
            );
        }
        // A tree range, a borrowed hash iterator and a map's keys or values are listed
        // snapshots, lent again at the same position.
        if matches!(
            ty,
            Type::Std(
                StdType::BTreeMapRange
                    | StdType::HashMapIter
                    | StdType::MapKeys
                    | StdType::MapValues,
                _
            )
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
}
