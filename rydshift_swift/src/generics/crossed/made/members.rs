//! What an impl gives as each type its trait's object fixes, of the impl's own types: an
//! associated type it declares, or one of a supertrait, which the impl of that supertrait gives at
//! the supertrait's types where its `Self` is the impl's self type.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::generics::type_params;
use crate::items::projected::instantiates;
use crate::types::substituted;

/// The proof of a supertrait's impl, and that supertrait at the types of the impl it stands on.
struct Declaring<'proof> {
    proof: &'proof Proof,
    trait_ref: TraitRef,
}

impl SwiftCodegen<'_> {
    /// What `implementation`, the impl `proof` selects, gives as `associated`, a type its trait's
    /// object fixes, of the impl's own types.
    pub(super) fn impl_member(
        &self,
        implementation: &Impl,
        proof: &Proof,
        associated: &AssociatedTypeId,
        span: SpanId,
    ) -> Option<Type> {
        if let Some(value) = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)
        {
            return Some(value.ty.clone());
        }
        let Some(trait_ref) = implementation.trait_ref.as_ref() else {
            self.error(span, "rydshift: a trait object made of an inherent impl");
            return None;
        };
        let Some(declaring) = self.declaring_proof(&proof.supertraits, trait_ref, associated)
        else {
            self.error(
                span,
                "rydshift: a trait object's impl whose supertraits' proofs declare no type the object fixes",
            );
            return None;
        };
        if let ProofSource::Local(symbol) = declaring.proof.source {
            return self.inherited_member(symbol, &declaring.trait_ref, associated, span);
        }
        let (ProofSource::Standard | ProofSource::Builtin, AssociatedTypeId::Std(standard)) =
            (&declaring.proof.source, associated)
        else {
            self.error(
                span,
                "rydshift: a trait object's impl stands on a supertrait's proof that selects no impl",
            );
            return None;
        };
        // The standard library's impl of the supertrait at the impl's types gives what it gives
        // of them.
        let mut at_impl = declaring.proof.clone();
        at_impl.trait_ref = declaring.trait_ref;
        self.given_type(&at_impl, *standard, span)
    }

    /// What the impl of the crate's `symbol` gives as `associated` where it is the impl of
    /// `trait_ref`: its parameters are what matching its self type and its trait's arguments to
    /// those of `trait_ref` makes them.
    fn inherited_member(
        &self,
        symbol: SymbolId,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        span: SpanId,
    ) -> Option<Type> {
        let Some(inherited) = self.context.index.implementation(symbol) else {
            self.error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let Some(value) = inherited
            .associated_types
            .iter()
            .find(|value| value.id == *associated)
        else {
            self.error(
                span,
                "rydshift: a trait impl without an associated type its trait declares",
            );
            return None;
        };
        let Some(implemented) = inherited.trait_ref.as_ref() else {
            self.error(
                span,
                "rydshift: a supertrait's proof that selects an inherent impl",
            );
            return None;
        };
        let wanted: Vec<Type> = type_params(&inherited.generics)
            .map(|param| Type::Parameter(param.id.clone()))
            .collect();
        let mut found = vec![None; wanted.len()];
        let matched = instantiates(&inherited.self_ty, &trait_ref.self_ty, &wanted, &mut found)
            && implemented.arguments.len() == trait_ref.arguments.len()
            && implemented
                .arguments
                .iter()
                .zip(&trait_ref.arguments)
                .all(|(declared, at)| instantiates(declared, at, &wanted, &mut found));
        // rustc selects the impl only where it applies, which fixes each of its parameters.
        let arguments = matched
            .then(|| found.into_iter().collect::<Option<Vec<Type>>>())
            .flatten();
        let Some(arguments) = arguments else {
            self.error(
                span,
                "rydshift: a supertrait's impl that does not apply to the impl a trait object is made of",
            );
            return None;
        };
        Some(substituted(
            &value.ty,
            &inherited.generics.params,
            &arguments,
        ))
    }

    /// The first of `proofs`, the proofs of the supertraits of `owner`, a trait at an impl's
    /// types, or of the proofs of their own supertraits, whose impl declares `associated`, with
    /// its supertrait at the impl's types.
    fn declaring_proof<'proof>(
        &self,
        proofs: &'proof [Proof],
        owner: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Option<Declaring<'proof>> {
        proofs.iter().find_map(|proof| {
            let trait_ref = self.supertrait_at(owner, proof.trait_ref.trait_id)?;
            let declares = if let ProofSource::Local(symbol) = proof.source {
                self.context
                    .index
                    .implementation(symbol)
                    .is_some_and(|implementation| {
                        implementation
                            .associated_types
                            .iter()
                            .any(|value| value.id == *associated)
                    })
            } else if let (
                ProofSource::Standard | ProofSource::Builtin,
                AssociatedTypeId::Std(standard),
            ) = (&proof.source, associated)
            {
                declares_standard(proof.trait_ref.trait_id, *standard)
            } else {
                false
            };
            if declares {
                Some(Declaring { proof, trait_ref })
            } else {
                self.declaring_proof(&proof.supertraits, &trait_ref, associated)
            }
        })
    }

    /// The supertrait `trait_id` of `owner`, at the types `owner` is at: as a trait of the
    /// crate's declares it of `Self`, or, of one of the standard library's, of the same `Self`
    /// and arguments.
    fn supertrait_at(&self, owner: &TraitRef, trait_id: TraitId) -> Option<TraitRef> {
        let TraitId::User(symbol) = owner.trait_id else {
            return Some(TraitRef {
                trait_id,
                self_ty: owner.self_ty.clone(),
                arguments: owner.arguments.clone(),
            });
        };
        let declared = self.context.index.trait_item(symbol)?;
        let bound = declared.generics.bounds.iter().find(|bound| {
            bound.trait_id == trait_id
                && matches!(&bound.self_ty, Type::Parameter(parameter) if parameter.is_self)
        })?;
        let at = |ty: &Type| {
            ty.with_parameters(&|parameter| {
                if parameter.is_self {
                    return Some(owner.self_ty.clone());
                }
                type_params(&declared.generics)
                    .filter(|param| !param.id.is_self)
                    .position(|param| param.id == *parameter)
                    .and_then(|position| owner.arguments.get(position))
                    .cloned()
            })
        };
        Some(TraitRef {
            trait_id,
            self_ty: owner.self_ty.clone(),
            arguments: bound.arguments.iter().map(at).collect(),
        })
    }
}

/// Whether `trait_id` is the trait of the standard library's that declares `associated`.
fn declares_standard(trait_id: TraitId, associated: StdAssociatedType) -> bool {
    let TraitId::Std(standard) = trait_id else {
        return false;
    };
    match associated {
        StdAssociatedType::Item => {
            matches!(standard, StdTrait::Iterator | StdTrait::IntoIterator)
        }
        StdAssociatedType::IntoIter => standard == StdTrait::IntoIterator,
        StdAssociatedType::Target => standard == StdTrait::Deref,
        StdAssociatedType::Output => matches!(
            standard,
            StdTrait::Binary(_)
                | StdTrait::Unary(_)
                | StdTrait::Index
                | StdTrait::SliceIndex
                | StdTrait::Future
                | StdTrait::FnOnce
                | StdTrait::Try
        ),
        StdAssociatedType::Err => standard == StdTrait::FromStr,
        StdAssociatedType::Error => matches!(standard, StdTrait::TryFrom | StdTrait::TryInto),
        StdAssociatedType::Hasher => standard == StdTrait::BuildHasher,
        StdAssociatedType::Residual => standard == StdTrait::Try,
        StdAssociatedType::TryType => standard == StdTrait::Residual,
        StdAssociatedType::Owned => standard == StdTrait::ToOwned,
    }
}
