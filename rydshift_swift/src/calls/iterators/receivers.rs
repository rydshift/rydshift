//! What an iterator method is called on, as the runtime's `Iter`: a standard iterator is one,
//! an iterator of the crate's or one a bound hands in is stepped by its impl, and what is only
//! `IntoIterator` is made one as its impl makes it.

mod boxed;
mod made;
mod types;

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type};

use crate::body::Lowering;
use crate::index::Owner;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal};
use crate::types::iterators::Asked;
use crate::types::iterators::yielded;
use crate::types::mutable_reference_is_object;
use crate::types::substituted::substituted;

pub(super) use types::trait_proof;
use types::{bound_item, has_vtable_proof, iterator_proof};
pub(in crate::calls) use types::{iterable_item, trait_proof_for};

/// Whose methods a call reaches through a `&mut` of an iterator.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reached {
    /// Rust's `impl Iterator for &mut I`'s: the call's `Self` is the `&mut`.
    Reference,
    /// The iterator's own: the call's `Self` is the iterator it borrows, which a method of
    /// `&mut self` is handed.
    Itself,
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

    /// `value`, of `ty`, as an iterator of the runtime's, of which code asks what `asked` says:
    /// `None` once what it cannot be one of is reported at `span`.
    pub(super) fn as_iter(
        &self,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        asked: Asked,
        reached: Reached,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (value, ty) = boxed::innermost_borrow(value, ty);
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
            | Type::RawPointer { .. }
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
        // An iterator of the runtime's is an object. A nonreplaceable one's `&mut` is a `MutRef`
        // so an assignment can replace it, and a call reads the iterator from that place.
        if yielded(iterator).is_some() {
            return Some(if borrowed && !mutable_reference_is_object(iterator) {
                value.member("value")
            } else {
                value
            });
        }
        // A box of one forwards to it what Rust's `impl Iterator for Box<I>` forwards, and steps
        // it by `next` for the rest, which reaches its closures in the same order.
        if let Type::Std(StdType::Box, parts) = iterator
            && parts.first().and_then(yielded).is_some()
        {
            return Some(value.member("value"));
        }
        // A box of one of the crate's forwards to it what Rust's `impl Iterator for Box<I>`
        // forwards, and takes Rust's defaults over its own `next` for the rest.
        if let Type::Std(StdType::Box, parts) = iterator
            && let Some(held) = parts.first()
        {
            // A trait object is stepped in the box that holds it, as the value itself.
            let (inner, held_value) = if borrowed && !matches!(held, Type::TraitObject(_)) {
                let reference = Type::Reference {
                    mutable: true,
                    pointee: Ty::new(held.clone()),
                };
                (reference, self.boxed_place(value, iterator, held, span)?)
            } else {
                (held.clone(), value.member("value"))
            };
            let stepped = self.as_iter(held_value, &inner, proofs, asked, reached, span)?;
            // Of a trait object, which is unsized, a box's `last` is Rust's default over its `next`.
            return Some(if matches!(held, Type::TraitObject(_)) {
                Runtime::Boxed.value().call_with(vec![Argument {
                    label: Some("object".to_owned()),
                    value: stepped,
                }])
            } else {
                Runtime::Boxed.value().call(vec![stepped])
            });
        }
        // An object of the crate's whose trait has an iterator supertrait, as a box holds it, is
        // stepped by its own view, of what its type fixes it to yield.
        if let Type::TraitObject(object) = iterator
            && matches!(object.trait_id, TraitId::User(_))
            && iterator_proof(proofs, iterator).is_none()
            && let Some((_, item)) = object
                .associated
                .iter()
                .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Item))
        {
            let base = self.object_base(Some(ty), value, span)?;
            let member = if matches!(ty, Type::Reference { mutable: true, .. }) {
                "borrowedIterator"
            } else {
                "heldIterator"
            };
            let made = base.member(member).call(Vec::new());
            return self.module.items_dropped(made, item, span);
        }
        // What is no iterator of the runtime's is one of the crate's or a bound's, whose proof the
        // driver hands.
        let Some(proof) = iterator_proof(proofs, iterator) else {
            self.module.error(
                span,
                "rydshift: an iterator stepped without the proof of its impl",
            );
            return None;
        };
        if matches!(proof.source, ProofSource::Vtable { .. }) || has_vtable_proof(proofs) {
            let base = self.object_base(Some(ty), value, span)?;
            // Behind a `&mut`, the object is stepped as Rust's `&mut` impl steps it; held directly,
            // as a box holds one, its own methods are reached where they are called.
            let member = if matches!(ty, Type::Reference { mutable: true, .. }) {
                "borrowedIterator"
            } else {
                "heldIterator"
            };
            let made = base.member(member).call(Vec::new());
            let projected = bound_item(proof);
            let item = self.fixed_projection(&projected).unwrap_or(projected);
            return self.module.items_dropped(made, &item, span);
        }
        // An impl of the crate's or a bound that makes it double-ended steps it from the back
        // too, and one that says its length asks it of its impl.
        let extension = |trait_id: StdTrait| {
            trait_proof(proofs, trait_id, iterator).filter(|extended| {
                matches!(
                    extended.source,
                    ProofSource::Local(_)
                        | ProofSource::EnclosingBound { .. }
                        | ProofSource::AssociatedTypeBound { .. }
                )
            })
        };
        let double_ended = extension(StdTrait::DoubleEndedIterator);
        let exact = extension(StdTrait::ExactSizeIterator);
        if let (Asked::ByType, ProofSource::Local(_), Type::Adt(symbol, _, _)) =
            (asked, &proof.source, iterator)
        {
            // What the runtime's adapters ask of an iterator beside its `next` is Rust's
            // default, which an impl of the crate's of these would not be where it is not handed.
            for (trait_id, handed) in [
                (StdTrait::DoubleEndedIterator, double_ended.is_some()),
                (StdTrait::ExactSizeIterator, exact.is_some()),
            ] {
                if !handed
                    && self
                        .module
                        .context
                        .index
                        .implements(*symbol, TraitId::Std(trait_id))
                {
                    self.module.error(
                        span,
                        "rydshift: an iterator capability without the proof of its impl",
                    );
                    return None;
                }
            }
        }
        if !matches!(
            proof.source,
            ProofSource::Local(_)
                | ProofSource::EnclosingBound { .. }
                | ProofSource::AssociatedTypeBound { .. }
        ) {
            self.module.error(
                span,
                "rydshift: an iterator of the standard library's that is no iterator of the runtime's",
            );
            return None;
        }
        if borrowed {
            let (holder, witnesses) = match (double_ended, exact) {
                (Some(back), Some(exact)) => (
                    Runtime::BorrowedBackExact,
                    vec![
                        self.module.witness_type(back, span)?,
                        self.module.witness_type(exact, span)?,
                    ],
                ),
                (Some(back), None) => (
                    Runtime::BorrowedBack,
                    vec![self.module.witness_type(back, span)?],
                ),
                (None, Some(exact)) => (
                    Runtime::BorrowedExact,
                    vec![self.module.witness_type(exact, span)?],
                ),
                (None, None) => (
                    Runtime::Borrowed,
                    vec![self.module.witness_type(proof, span)?],
                ),
            };
            let mut handed = vec![Argument::unlabelled(value)];
            if reached == Reached::Itself {
                handed.push(Argument {
                    label: Some("reachesOwn".to_owned()),
                    value: SwiftExpression::Literal(Literal::Bool(true)),
                });
            }
            let held = SwiftExpression::TypeName(holder.ty(witnesses)).call_with(handed);
            return self.stepped_items_dropped(held, proof, span);
        }
        // What the adapter owns it drops as the adapter drops.
        let dropped = self.module.has_glue(iterator, span)?;
        let (holder, witnesses) = match (double_ended, exact) {
            (Some(back), Some(exact)) => (
                Runtime::SteppedBackExact,
                vec![
                    self.module.witness_type(back, span)?,
                    self.module.witness_type(exact, span)?,
                ],
            ),
            (Some(double_ended), None) => (
                Runtime::SteppedBack,
                vec![self.module.witness_type(double_ended, span)?],
            ),
            (None, Some(exact)) => (
                Runtime::SteppedExact,
                vec![self.module.witness_type(exact, span)?],
            ),
            (None, None) if dropped => (
                Runtime::SteppedOwning,
                vec![self.module.witness_type(proof, span)?],
            ),
            (None, None) => (
                Runtime::Stepped,
                vec![self.module.witness_type(proof, span)?],
            ),
        };
        let mut handed = vec![value];
        // `SteppedBack` is always handed what drops what it steps, and `SteppedExact` where that
        // has glue.
        if dropped || matches!(holder, Runtime::SteppedBack | Runtime::SteppedBackExact) {
            handed.push(self.module.dropping_closure(iterator, span)?);
        }
        let held = SwiftExpression::TypeName(holder.ty(witnesses)).call(handed);
        self.stepped_items_dropped(held, proof, span)
    }

    /// `held`, which steps the iterator the impl `proof` selects, dropping each item the
    /// standard library passes over as Rust's defaults drop it: an impl of the crate's gives
    /// items of the type it names, and a bound those of the type its projection is fixed to, or
    /// those whose drop this code is handed.
    fn stepped_items_dropped(
        &self,
        held: SwiftExpression,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let item = match self.local_item(proof) {
            Some(item) => item,
            None => {
                let projected = bound_item(proof);
                self.fixed_projection(&projected).unwrap_or(projected)
            }
        };
        self.module.items_dropped(held, &item, span)
    }

    /// The type the generics of the item being lowered fix `projected` to, where they fix it.
    fn fixed_projection(&self, projected: &Type) -> Option<Type> {
        let (owner, function) = self.module.context.index.function(self.item)?;
        let parent = match owner {
            Owner::Module => None,
            Owner::Inherent(implementation) | Owner::TraitImpl(implementation) => {
                Some(&implementation.generics)
            }
            Owner::Trait(trait_item) => Some(&trait_item.generics),
        };
        parent
            .into_iter()
            .flat_map(|generics| &generics.projections)
            .chain(&function.generics.projections)
            .find(|equality| equality.projection == *projected)
            .map(|equality| equality.value.clone())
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

/// The runtime's iterator over what a `&mut` of `of`, a vector or a `MutSlice`, lends: the place
/// of each element, or the element where `objects` says a `&mut` of one is the object it is.
fn lent_places(of: SwiftExpression, objects: bool) -> SwiftExpression {
    of.member(if objects { "iterObjects" } else { "iterMut" })
        .call(Vec::new())
}
