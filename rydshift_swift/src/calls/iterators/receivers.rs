//! What an iterator method is called on, as the runtime's `Iter`: a standard iterator is one,
//! an iterator of the crate's or one a bound hands in is stepped by its impl, and what is only
//! `IntoIterator` is made one as its impl makes it.

mod boxed;
mod types;

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::body::Lowering;
use crate::index::Owner;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;
use crate::types::{changed_in_place, mutable_reference_is_object, substituted, yielded};

use types::{bound_item, has_vtable_proof, iterator_proof};
pub(super) use types::{iterable_item, trait_proof, trait_proof_for};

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
            let (inner, held_value) = if borrowed {
                let reference = Type::Reference {
                    mutable: true,
                    pointee: Box::new(held.clone()),
                };
                (reference, self.boxed_place(value, iterator, held, span)?)
            } else {
                (held.clone(), value.member("value"))
            };
            let stepped = self.as_iter(held_value, &inner, proofs, span)?;
            return Some(Runtime::Boxed.value().call(vec![stepped]));
        }
        let Some(proof) = iterator_proof(proofs, iterator) else {
            return self
                .module
                .unsupported(Some(span), "an iterator of this type");
        };
        if matches!(proof.source, ProofSource::Vtable { .. }) || has_vtable_proof(proofs) {
            let base = self.object_base(Some(ty), value, span)?;
            let made = base.member("borrowedIterator").call(Vec::new());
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
        if let (ProofSource::Local(_), Type::Adt(symbol, _, _)) = (&proof.source, iterator) {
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
            return self
                .module
                .unsupported(Some(span), "an iterator of this type");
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
            let held = SwiftExpression::TypeName(holder.ty(witnesses)).call(vec![value]);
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
            // What a `&mut` of a slice or an array lends is the place of each element, through
            // the runtime's `MutSlice` of them.
            (Type::Slice(element) | Type::Array { element, .. }, Borrow::Mutable) => {
                let slice = self.mutable_slice(value, held, span)?;
                if changed_in_place(element) {
                    elements(slice.member("shared"), Reading::Coercible)
                } else {
                    elements(slice.member("places").call(Vec::new()), Reading::Coercible)
                }
            }
            (Type::Std(StdType::Vec, _), Borrow::Shared) => {
                elements(value.member("elements"), Reading::Coercible)
            }
            // An owned vector's iterator holds its buffer, which a `collect` of it may reuse.
            (Type::Std(StdType::Vec, arguments), Borrow::Owned) => {
                value
                    .member("intoIter")
                    .call(vec![SwiftExpression::Implicit(
                        owned(arguments.first()).case().to_owned(),
                    )])
            }
            (Type::Array { element, .. }, Borrow::Owned) => elements(value, owned(Some(element))),
            (Type::Array { .. }, Borrow::Shared) | (Type::Slice(_), Borrow::Shared) => {
                elements(value, Reading::Coercible)
            }
            (Type::Std(StdType::Option, _), Borrow::Owned | Borrow::Shared) => {
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", value)
            }
            // What a `&mut` of an option lends is the place of its payload, or the payload where
            // it is an object of the runtime's.
            (Type::Std(StdType::Option, payloads), Borrow::Mutable) => {
                let lent = if payloads.first().is_some_and(changed_in_place) {
                    value.member("value")
                } else {
                    value.member("asMut").call(Vec::new())
                };
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", lent)
            }
            // A result gives, lends or lends the place of what `Ok` holds.
            (Type::Std(StdType::Result, _), Borrow::Owned | Borrow::Shared) => {
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", value.member("ok").call(Vec::new()))
            }
            (Type::Std(StdType::Result, parts), Borrow::Mutable) => {
                let method = match (
                    parts.first().is_some_and(changed_in_place),
                    parts.get(1).is_some_and(changed_in_place),
                ) {
                    (false, false) => "asMut",
                    (true, false) => "asMutOkObject",
                    (false, true) => "asMutErrObject",
                    (true, true) => "asMutObjects",
                };
                let lent = value.member(method).call(Vec::new());
                SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
                    .call_labelled("optional", lent.member("ok").call(Vec::new()))
            }
            // A channel's receiver gives what is sent until every sender is gone: by its own
            // iterator where it is given up, which drops it, and by one that borrows it otherwise.
            (Type::Std(StdType::Receiver, _), Borrow::Owned) => {
                value.member("intoIter").call(Vec::new())
            }
            (Type::Std(StdType::Receiver, _), Borrow::Shared) => {
                value.member("iter").call(Vec::new())
            }
            // A collection of `std::collections` lends its elements, or a map the places of its
            // values, or the values themselves where they are objects; or gives them up.
            // Each collection drops what it has not given up its own way.
            (Type::Std(_, _), Borrow::Owned)
                if let Some(kind) = CollectionKind::of(held)
                    && self.module.has_glue(held, span)? =>
            {
                return self.given_up(value, held, kind, span);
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
