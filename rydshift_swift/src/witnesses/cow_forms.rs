//! The witnesses of the standard library's impls for a `Cow` that a call hands beside the witness
//! of an impl of the crate's for every `Cow` of the same type parameter. Generic code holds one
//! value of that parameter, the impl's witness's `Value`, so each standard witness is written at
//! the form that impl holds a `Cow` at: of the `MutRef` of what it borrows where the impl keeps
//! where that lies, and of the value of what it borrows where it keeps none.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::cow_views::cow_view;
use super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::drops::Glue;
use crate::runtime::{PlacedName, Runtime};
use crate::swift::Type as SwiftType;

/// What a `Cow`, of `ty`, borrows and what owns one.
fn cow_parts(ty: &Type) -> Option<(&Type, &Type)> {
    let Type::Std(StdType::Cow, parts) = ty else {
        return None;
    };
    let [borrowed, owned] = parts.as_slice() else {
        return None;
    };
    Some((borrowed, owned))
}

impl SwiftCodegen<'_> {
    /// `witnesses`, one for each of `handed`, a call's bounds and their proofs, each of the
    /// standard library's for a `Cow` written at the form of the crate's impl for every `Cow` that
    /// another of `handed` proves of the same type parameter.
    pub(crate) fn cow_formed_witnesses(
        &self,
        handed: &[(&TraitRef, &Proof)],
        witnesses: Vec<SwiftType>,
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        handed
            .iter()
            .zip(witnesses)
            .map(
                |(bound, witness)| match self.crate_cow_form(handed, *bound) {
                    Some(kept) if cow_view(bound.1.trait_ref.trait_id) => {
                        match self.formed_cow_view(bound.1, kept, span) {
                            Some(formed) => formed,
                            None => Some(witness),
                        }
                    }
                    Some(kept) => self.formed_cow_witness(bound.1, kept, span),
                    None => Some(witness),
                },
            )
            .collect()
    }

    /// Whether the crate's impl for every `Cow` that one of `handed` proves of what `bound` bounds,
    /// whose proof is the standard library's for a `Cow`, keeps where what it borrows lies: none
    /// where no such impl is handed for the same type parameter. Where `proof` lends what the `Cow`
    /// borrows, at a place the driver laid out, an impl that keeps none is noted as one that must.
    fn crate_cow_form(
        &self,
        handed: &[(&TraitRef, &Proof)],
        (bound, proof): (&TraitRef, &Proof),
    ) -> Option<bool> {
        if !matches!(proof.source, ProofSource::Standard) {
            return None;
        }
        cow_parts(&proof.trait_ref.self_ty)?;
        let view = cow_view(proof.trait_ref.trait_id);
        if !view && Witnessed::of(proof.trait_ref.trait_id).is_none() {
            return None;
        }
        handed.iter().find_map(|(other_bound, other)| {
            let ProofSource::Local(symbol) = &other.source else {
                return None;
            };
            if other_bound.self_ty != bound.self_ty
                || other.trait_ref.self_ty != proof.trait_ref.self_ty
            {
                return None;
            }
            let implementation = self.context.index.implementation(*symbol)?;
            let (param, _) = cow_parts(&implementation.self_ty)?;
            if !matches!(param, Type::Parameter(_)) {
                return None;
            }
            let kept = self.held_reference(&Type::Reference {
                mutable: false,
                pointee: Ty::new(param.clone()),
            });
            if view && !kept && proof.elements.is_some() {
                self.context
                    .addresses
                    .borrow_mut()
                    .through(param.clone(), param.clone());
            }
            Some(kept)
        })
    }

    /// How code holds a value of `param`, a type parameter, at `argument`, a `Cow` that one of
    /// `handed` proves a bound of the parameter's of by the crate's impl for every `Cow`, where that
    /// impl holds it otherwise than the crate does: how it holds the borrow, and the `Cow`. `None`
    /// for any other.
    pub(crate) fn formed_cow_type(
        &self,
        param: &Type,
        argument: &Type,
        handed: &[(&TraitRef, &Proof)],
        span: SpanId,
    ) -> Option<Option<[SwiftType; 2]>> {
        let (borrowed, owned) = cow_parts(argument)?;
        let kept = handed.iter().find_map(|(bound, proof)| {
            (bound.self_ty == *param && proof.trait_ref.self_ty == *argument)
                .then(|| self.keeping_cow_impl(proof))
                .flatten()
        })?;
        let types = || {
            Some((
                self.swift_type(argument, Some(span))?,
                self.swift_type(borrowed, Some(span))?,
                self.swift_type(owned, Some(span))?,
            ))
        };
        let Some((own, lent, owner)) = types() else {
            return Some(None);
        };
        let borrow = if kept {
            runtime_type(Runtime::MutRef, vec![lent])
        } else {
            lent
        };
        let form = runtime_type(Runtime::Cow, vec![borrow.clone(), owner]);
        (form != own).then_some(Some([borrow, form]))
    }

    /// The glue handed for `param` at `argument`, where code holds it as `formed_cow_type` says: that
    /// of a `Cow` it holds so, which drops what one owns. `None` for any other.
    pub(crate) fn formed_cow_glue(
        &self,
        param: &Type,
        argument: &Type,
        handed: &[(&TraitRef, &Proof)],
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let (_, owned) = cow_parts(argument)?;
        let formed = self.formed_cow_type(param, argument, handed, span)?;
        Some(formed.and_then(|[borrow, form]| {
            Some(if self.glue(argument) == Glue::Nothing {
                Runtime::NoGlue.ty(vec![form])
            } else {
                let owned = self.drop_glue_type(owned, span)?;
                runtime_type(Runtime::Placed(PlacedName::CowGlue), vec![borrow, owned])
            })
        }))
    }

    /// Whether the crate's impl for every `Cow` that `proof` selects keeps where what its `Cow`
    /// borrows lies: none where it selects no such impl.
    fn keeping_cow_impl(&self, proof: &Proof) -> Option<bool> {
        let ProofSource::Local(symbol) = &proof.source else {
            return None;
        };
        let implementation = self.context.index.implementation(*symbol)?;
        let (param, _) = cow_parts(&implementation.self_ty)?;
        matches!(param, Type::Parameter(_)).then(|| {
            self.held_reference(&Type::Reference {
                mutable: false,
                pointee: Ty::new(param.clone()),
            })
        })
    }

    /// The witness of `proof`, the standard library's impl for a `Cow`, at the form the crate's
    /// impl for every `Cow` holds it at: of the `MutRef` of what it borrows where `kept`, the
    /// borrow's witness that of the reference generic code holds and its `ToOwned` that of a
    /// `HeldOwning`, and otherwise of the value of what it borrows, by their own witnesses.
    fn formed_cow_witness(&self, proof: &Proof, kept: bool, span: SpanId) -> Option<SwiftType> {
        let (borrowed, owned) = cow_parts(&proof.trait_ref.self_ty)?;
        let witnessed = Witnessed::of(proof.trait_ref.trait_id)?;
        let lent = self.swift_type(borrowed, Some(span))?;
        let place = runtime_type(Runtime::MutRef, vec![lent.clone()]);
        let nested = proof
            .nested
            .iter()
            .enumerate()
            .map(|(position, nested)| {
                if nested.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned) {
                    let owning = self.owned_witness(nested, span)?;
                    return Some(if kept {
                        runtime_type(
                            Runtime::Placed(PlacedName::HeldOwning),
                            vec![place.clone(), owning],
                        )
                    } else {
                        owning
                    });
                }
                let inner = self.witness_type(nested, span)?;
                // The first is of what the `Cow` borrows, as its borrow holds it.
                if position == 0 && kept {
                    Some(kept_borrow_witness(witnessed, &lent, inner))
                } else {
                    Some(inner)
                }
            })
            .collect::<Option<Vec<_>>>()?;
        let borrow = if kept { place } else { lent };
        let owner = self.swift_type(owned, Some(span))?;
        Some(runtime_type(Runtime::Cow, vec![borrow, owner]).member(witnessed.name(), nested))
    }
}

/// The witness of `witnessed` of a shared reference generic code holds as the `MutRef` of where a
/// value of `lent` lies, by `inner`, the witness of the value, as `reference_witness` writes it.
fn kept_borrow_witness(witnessed: Witnessed, lent: &SwiftType, inner: SwiftType) -> SwiftType {
    let name = witnessed.name();
    let place = || runtime_type(Runtime::MutRef, vec![lent.clone()]);
    match witnessed {
        Witnessed::Format(FmtTrait::Display) => runtime_type(
            Runtime::Unspecialized,
            vec![place().member(name, vec![inner])],
        ),
        Witnessed::Format(_) | Witnessed::Hash => place().member(name, vec![inner]),
        Witnessed::PartialEq | Witnessed::PartialOrd | Witnessed::Ord => {
            let referring = || runtime_type(Runtime::HeldPlace, vec![lent.clone()]);
            runtime_type(
                Runtime::Compared,
                vec![
                    referring(),
                    referring(),
                    runtime_type(Runtime::SharedReference, Vec::new()),
                ],
            )
            .member(name, vec![inner])
        }
        // A `Cow`'s impls of these take no witness of what it borrows.
        Witnessed::Clone | Witnessed::Copy | Witnessed::Hasher => inner,
    }
}
