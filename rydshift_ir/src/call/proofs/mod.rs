//! A proof as the handle many places share, and the proofs the standard library's impls make.

mod mapped;
mod shared;

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use super::{EqCapability, Proof, ProofNode, ProofSource, Recurrence, TraitId, TrustedCapability};
use crate::generics::TraitRef;
use crate::std_item::{StdTrait, StdType};
use crate::types::Type;

impl Proof {
    pub fn new(node: ProofNode) -> Self {
        Self(Arc::new(node))
    }

    /// The proof with `overflow` as the overflow behavior of the item that selected it.
    pub fn with_overflow(mut self, overflow: Option<crate::operator::Overflow>) -> Self {
        self.overflow = overflow;
        self
    }

    /// What tells this proof apart from every other one alive: where its node is.
    pub fn place(&self) -> usize {
        Arc::as_ptr(&self.0).addr()
    }

    /// How many handles hold this proof's node, this one among them.
    pub fn holders(&self) -> usize {
        Arc::strong_count(&self.0)
    }
}

impl Proof {
    /// The proof of `trait_id`, `Deref` or `DerefMut`, of the pointer this proof's type pins, where
    /// it is a pin of other than a reference or a box, whose pin reaches what they point to as
    /// they do.
    pub fn pinned_pointer(&self, trait_id: StdTrait) -> Option<&Proof> {
        let Type::Std(StdType::Pin, pinned) = self.trait_ref.self_ty.peel_references() else {
            return None;
        };
        let pointer = pinned.first()?;
        if matches!(pointer, Type::Reference { .. } | Type::Std(StdType::Box, _)) {
            return None;
        }
        self.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(trait_id)
                && nested.trait_ref.self_ty == *pointer
        })
    }
}

impl Deref for Proof {
    type Target = ProofNode;

    fn deref(&self) -> &ProofNode {
        &self.0
    }
}

/// A proof changed in one place is that place's own: its node is copied first where others share
/// it.
impl DerefMut for Proof {
    fn deref_mut(&mut self) -> &mut ProofNode {
        Arc::make_mut(&mut self.0)
    }
}

impl Proof {
    /// A proof by the standard library's own impl of `trait_ref`, standing on `nested`.
    pub fn standard(trait_ref: TraitRef, nested: Vec<Proof>) -> Self {
        Self::new(ProofNode {
            trait_ref,
            declared_trait_ref: None,
            source: ProofSource::Standard,
            type_arguments: Vec::new(),
            const_arguments: Vec::new(),
            nested: nested.into_boxed_slice(),
            supertraits: Vec::new(),
            members: Vec::new(),
            objects: Vec::new(),
            overflow: None,
            layouts: None,
            elements: None,
            eq: EqCapability::No,
            asserted: None,
            trusted: TrustedCapability::No,
            object_copy: None,
            recurrence: Recurrence::Own,
        })
    }

    /// The standard library's `Extend` of `extended` by `item`: a tuple's extends each of its
    /// collections by the matching part of each item, as Rust's impl for tuples does.
    pub fn standard_extend(extended: Type, item: Type) -> Self {
        let nested = match (&extended, &item) {
            (Type::Tuple(fields), Type::Tuple(items)) => fields
                .iter()
                .zip(items)
                .map(|(field, item)| Self::standard_extend(field.clone(), item.clone()))
                .collect(),
            _ => Vec::new(),
        };
        Self::standard(
            TraitRef::of_types(TraitId::Std(StdTrait::Extend), extended, vec![item]),
            nested,
        )
    }

    /// The `Clone` a conversion of the standard library's this proves clones what it borrows by:
    /// a bound of the `From` impl it selects, of the `From` an `Into` holds, or of the `ToOwned`
    /// by which a `Cow` owns what it borrows.
    pub fn conversion_clone(&self) -> Option<&Proof> {
        self.nested.iter().find_map(|nested| {
            if nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone) {
                Some(nested)
            } else if [StdTrait::From, StdTrait::ToOwned]
                .into_iter()
                .any(|trait_id| nested.trait_ref.trait_id == TraitId::Std(trait_id))
            {
                nested.conversion_clone()
            } else {
                None
            }
        })
    }
}
