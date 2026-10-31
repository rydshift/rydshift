//! What an iterator method is called on, as the runtime's `Iter`: a standard iterator is one,
//! an iterator of the crate's or one a bound hands in is stepped by its impl, and what is only
//! `IntoIterator` is made one as its impl makes it.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;
use crate::types::{changed_in_place, substituted, yielded};
use crate::witnesses::associated::associated_bound_member;

/// The proof among `proofs`, or nested in one, that `ty` is an iterator.
fn iterator_proof<'proof>(proofs: &'proof [Proof], ty: &Type) -> Option<&'proof Proof> {
    trait_proof(proofs, StdTrait::Iterator, ty)
}

/// The proof among `proofs`, or nested in one, that `ty` implements `trait_id`.
pub(super) fn trait_proof<'proof>(
    proofs: &'proof [Proof],
    trait_id: StdTrait,
    ty: &Type,
) -> Option<&'proof Proof> {
    proofs.iter().find_map(|proof| {
        if proof.trait_ref.trait_id == TraitId::Std(trait_id) && proof.trait_ref.self_ty == *ty {
            Some(proof)
        } else {
            trait_proof(&proof.nested, trait_id, ty)
        }
    })
}

/// What `iterable` yields made an iterator by its `IntoIterator`, where it is known here: an
/// iterator's items, a collection's elements, or a borrow of each where it is borrowed.
pub(super) fn iterable_item(iterable: &Type) -> Option<Type> {
    if let Some(item) = yielded(iterable.peel_references()) {
        return Some(item);
    }
    let (mutable, held) = if let Type::Reference { mutable, pointee } = iterable {
        (Some(*mutable), pointee.as_ref())
    } else {
        (None, iterable)
    };
    let element = if let Type::Std(StdType::Vec | StdType::Option, parts) = held {
        parts.first()?
    } else if let Type::Array { element, .. } | Type::Slice(element) = held {
        element.as_ref()
    } else {
        return None;
    };
    Some(match mutable {
        Some(mutable) => Type::Reference {
            mutable,
            pointee: Box::new(element.clone()),
        },
        None => element.clone(),
    })
}

impl<'ir> Lowering<'ir, '_> {
    /// What the crate's impl of `Iterator` that `proof` selects yields, at the proof's types.
    fn local_item(&self, proof: &Proof) -> Option<Type> {
        let ProofSource::Local(symbol) = proof.source else {
            return None;
        };
        let implementation = self.module.context.index.implementation(symbol)?;
        let item = implementation
            .associated_types
            .iter()
            .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Item))?;
        Some(substituted(
            &item.ty,
            &implementation.generics.params,
            &proof.type_arguments,
        ))
    }

    /// `value`, of `ty`, as an iterator of the runtime's: `None` once what it cannot be one of
    /// is reported at `span`.
    pub(super) fn as_iter(
        &self,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (borrowed, iterator) = match ty {
            Type::Reference {
                mutable: true,
                pointee,
            } => (true, pointee.as_ref()),
            // A shared reference is the value it refers to.
            Type::Reference {
                mutable: false,
                pointee,
            } => (false, pointee.as_ref()),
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
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => (false, ty),
        };
        // An iterator of the runtime's is an object, which a `&mut` of is.
        if yielded(iterator).is_some() {
            return Some(value);
        }
        // A box of one forwards to it what Rust's `impl Iterator for Box<I>` forwards, and steps
        // it by `next` for the rest, which reaches its closures in the same order.
        if let Type::Std(StdType::Box, parts) = iterator
            && parts.first().and_then(yielded).is_some()
        {
            return Some(value.member("value"));
        }
        let Some(proof) = iterator_proof(proofs, iterator) else {
            return self
                .module
                .unsupported(Some(span), "an iterator of this type");
        };
        if let (ProofSource::Local(_), Type::Adt(symbol, _)) = (&proof.source, iterator) {
            // What the runtime's adapters ask of an iterator beside its `next` is Rust's
            // default, which an impl of the crate's of these would not be.
            for extension in [StdTrait::DoubleEndedIterator, StdTrait::ExactSizeIterator] {
                if self
                    .module
                    .context
                    .index
                    .implements(*symbol, TraitId::Std(extension))
                {
                    return self.module.unsupported(
                        Some(span),
                        "an iterator of the crate's that is double-ended or knows its length",
                    );
                }
            }
        }
        if !matches!(
            proof.source,
            ProofSource::Local(_)
                | ProofSource::EnclosingBound { .. }
                | ProofSource::AssociatedTypeBound { .. }
        ) {
            return self
                .module
                .unsupported(Some(span), "an iterator of this type");
        }
        // The defaults of its impl would pass over items without dropping them.
        let item_glue = match self.local_item(proof) {
            Some(item) => self.module.has_glue(&item, span)?,
            None => false,
        };
        if item_glue {
            return self.module.unsupported(
                Some(span),
                "an iterator with a destructor handed to the standard library",
            );
        }
        // A bound that makes it double-ended steps it from the back too, and one that says its
        // length asks it of its impl.
        let extension = |trait_id: StdTrait| {
            trait_proof(proofs, trait_id, iterator).filter(|extended| {
                matches!(
                    extended.source,
                    ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
                )
            })
        };
        let double_ended = extension(StdTrait::DoubleEndedIterator);
        let exact = extension(StdTrait::ExactSizeIterator);
        if borrowed {
            if double_ended.is_some() || exact.is_some() {
                return self.module.unsupported(
                    Some(span),
                    "a `&mut` of an iterator a bound makes double-ended or of a known length handed to the standard library",
                );
            }
            let witness = self.module.witness_type(proof, span)?;
            return Some(
                SwiftExpression::TypeName(Runtime::Borrowed.ty(vec![witness])).call(vec![value]),
            );
        }
        // What the adapter owns it drops as the adapter drops.
        let dropped = self.module.has_glue(iterator, span)?;
        let (holder, witness) = match (double_ended, exact) {
            (Some(_), Some(_)) => {
                return self.module.unsupported(
                    Some(span),
                    "an iterator a bound makes both double-ended and of a known length handed to the standard library",
                );
            }
            (Some(double_ended), None) => (
                Runtime::SteppedBack,
                self.module.witness_type(double_ended, span)?,
            ),
            (None, Some(exact)) => (
                Runtime::SteppedExact,
                self.module.witness_type(exact, span)?,
            ),
            (None, None) if dropped => (
                Runtime::SteppedOwning,
                self.module.witness_type(proof, span)?,
            ),
            (None, None) => (Runtime::Stepped, self.module.witness_type(proof, span)?),
        };
        let mut handed = vec![value];
        // `SteppedBack` is always handed what drops what it steps, and `SteppedExact` where that
        // has glue.
        if dropped || holder == Runtime::SteppedBack {
            handed.push(self.module.dropping_closure(iterator, span)?);
        }
        Some(SwiftExpression::TypeName(holder.ty(vec![witness])).call(handed))
    }

    /// `value`, of `ty`, which the standard library takes as `impl IntoIterator`, made the
    /// iterator of the runtime's `iterator` by the `into_iter` of the impl `proof` selects: one a
    /// bound hands in or the crate writes is the witness's, stepped by the impl of `Iterator` it
    /// names and dropped as the iterator of the runtime's drops.
    pub(crate) fn coerced_iterable(
        &self,
        value: SwiftExpression,
        ty: &Type,
        iterator: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !matches!(
            proof.source,
            ProofSource::Local(_)
                | ProofSource::EnclosingBound { .. }
                | ProofSource::AssociatedTypeBound { .. }
        ) {
            return self.iterator_of(value, ty, std::slice::from_ref(proof), span);
        }
        let made = self
            .module
            .given_type(proof, StdAssociatedType::IntoIter, span)?;
        let Some(item) = yielded(iterator) else {
            self.module.error(
                span,
                "rydshift: a value made an iterator of other than the runtime's",
            );
            return None;
        };
        // The defaults of the impl it is stepped by would pass over items without dropping them.
        if self.module.has_glue(&item, span)? {
            return self.module.unsupported(
                Some(span),
                "an iterator with a destructor handed to the standard library",
            );
        }
        // The IR types the iterator by what it was made of, so where only what it makes has glue,
        // nothing would drop it.
        if self.module.has_glue(&made, span)? && !self.module.has_glue(iterator, span)? {
            return self.module.unsupported(
                Some(span),
                "an iterator with a destructor made of a value without one",
            );
        }
        let witness = self.module.witness_type(proof, span)?;
        let stepping = witness.clone().member(
            &associated_bound_member(StdAssociatedType::IntoIter.as_str(), 0),
            Vec::new(),
        );
        let iterator = SwiftExpression::TypeName(witness)
            .member("intoIter")
            .call(vec![value])
            .tried();
        Some(if self.module.has_glue(&made, span)? {
            SwiftExpression::TypeName(Runtime::SteppedOwning.ty(vec![stepping]))
                .call(vec![iterator, self.module.dropping_closure(&made, span)?])
        } else {
            SwiftExpression::TypeName(Runtime::Stepped.ty(vec![stepping])).call(vec![iterator])
        })
    }

    /// `value`, of `ty`, made an iterator as its `IntoIterator` makes one: an iterator is its
    /// own, a collection gives up its elements, or lends them where it is borrowed. One that gives
    /// up items with a destructor drops those the standard library drops.
    pub(crate) fn iterator_of(
        &self,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let made = self.made_iterator(value, ty, proofs, span)?;
        // An iterator of the standard library's drops its items as it was made to.
        if yielded(ty.peel_references()).is_some() {
            return Some(made);
        }
        match iterable_item(ty) {
            Some(item) => self.module.items_dropped(made, &item, span),
            None => Some(made),
        }
    }

    fn made_iterator(
        &self,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (borrow, held) = match ty {
            Type::Reference {
                mutable: true,
                pointee,
            } => (Borrow::Mutable, pointee.as_ref()),
            Type::Reference {
                mutable: false,
                pointee,
            } => (Borrow::Shared, pointee.as_ref()),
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
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => (Borrow::Owned, ty),
        };
        // What a borrowing iterator lends the standard library reads by position wherever,
        // and what an owning one gives up only uncoerced, and only where it is `Copy`.
        let owned = |element: Option<&Type>| {
            if element.is_some_and(|element| self.module.is_copy(element)) {
                Reading::Positional
            } else {
                Reading::Sequential
            }
        };
        Some(match (held, borrow) {
            // What a `&mut` of a vector lends is the place of each element, or the element
            // itself where it is an object of the runtime's.
            (Type::Std(StdType::Vec, arguments), Borrow::Mutable) => {
                if arguments.first().is_some_and(changed_in_place) {
                    elements(value.member("elements"), Reading::Coercible)
                } else {
                    elements(value.member("places").call(Vec::new()), Reading::Coercible)
                }
            }
            (Type::Slice(element), Borrow::Mutable) => {
                if changed_in_place(element) {
                    elements(value.member("shared"), Reading::Coercible)
                } else {
                    elements(value.member("places").call(Vec::new()), Reading::Coercible)
                }
            }
            (Type::Std(StdType::Vec, _), Borrow::Shared) => {
                elements(value.member("elements"), Reading::Coercible)
            }
            (Type::Std(StdType::Vec, arguments), Borrow::Owned) => {
                elements(value.member("elements"), owned(arguments.first()))
            }
            (Type::Array { element, .. }, Borrow::Owned) => elements(value, owned(Some(element))),
            (Type::Array { .. }, Borrow::Shared) | (Type::Slice(_), Borrow::Shared) => {
                elements(value, Reading::Coercible)
            }
            (Type::Std(StdType::Option, _), Borrow::Owned | Borrow::Shared) => {
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", value)
            }
            // A collection of `std::collections` lends its elements, or a map the places of its
            // values, or the values themselves where they are objects; or gives them up.
            // Each collection drops what it has not given up its own way.
            (Type::Std(_, _), Borrow::Owned)
                if CollectionKind::of(held).is_some() && self.module.has_glue(held, span)? =>
            {
                return self.module.unsupported(
                    Some(span),
                    "a collection given up by its iterator that holds values with a destructor",
                );
            }
            (Type::Std(_, arguments), Borrow::Shared | Borrow::Mutable | Borrow::Owned)
                if let Some(kind) = CollectionKind::of(held) =>
            {
                let name = match borrow {
                    Borrow::Owned => "intoIter",
                    Borrow::Shared => "iter",
                    Borrow::Mutable => {
                        let changed = match kind {
                            CollectionKind::HashMap | CollectionKind::BTreeMap => arguments.get(1),
                            CollectionKind::VecDeque => arguments.first(),
                            CollectionKind::HashSet
                            | CollectionKind::BTreeSet
                            | CollectionKind::BinaryHeap => None,
                        };
                        match changed {
                            Some(part) if !changed_in_place(part) => "iterMut",
                            Some(_) | None => "iter",
                        }
                    }
                };
                value.member(name).call(Vec::new())
            }
            (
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
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Host(_),
                Borrow::Owned | Borrow::Shared | Borrow::Mutable,
            ) => {
                let iterator = self.as_iter(value, ty, proofs, span)?;
                // A `&mut` of an iterator of the standard library's is Rust's `&mut I`.
                if matches!(borrow, Borrow::Mutable) && yielded(held).is_some() {
                    iterator.member("byRef").call(Vec::new())
                } else {
                    iterator
                }
            }
        })
    }
}

/// How an iterable is held.
#[derive(Clone, Copy)]
enum Borrow {
    Owned,
    Shared,
    Mutable,
}

/// How the standard library may read an iterator by position: the runtime's `Access`.
#[derive(Clone, Copy)]
pub(super) enum Reading {
    Sequential,
    Positional,
    Coercible,
}

impl Reading {
    fn case(self) -> &'static str {
        match self {
            Reading::Sequential => "sequential",
            Reading::Positional => "positional",
            Reading::Coercible => "coercible",
        }
    }
}

/// The runtime's iterator over the elements `of` holds, read by position as `reading` says.
fn elements(of: SwiftExpression, reading: Reading) -> SwiftExpression {
    SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new())).call(vec![
        of,
        SwiftExpression::Implicit(reading.case().to_owned()),
    ])
}
