//! A value of an associated type generic over parameters of its own, which the callee holds as
//! `Any` and the caller as the type the impl the call selects gives: it is that type toward the
//! callee, and read back as it toward the caller. The call knows that type from the proof of the
//! callee's bound by the trait, of the impl it selects.

use std::cell::RefCell;

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Instantiation, Toward};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::swift::{Cast, Expression as SwiftExpression};
use crate::types::substituted::{substituted, substituted_arguments};

impl SwiftCodegen<'_> {
    /// Each projection of an associated type generic over parameters of its own that `declared`,
    /// the callee's types, names, as `instantiation` instantiates it, with the type the impl of
    /// its trait that one of `proofs` selects gives at its own arguments.
    pub(in crate::generics) fn erased_normalized<'declared>(
        &self,
        declared: impl Iterator<Item = &'declared Type>,
        instantiation: &Instantiation,
        proofs: impl Iterator<Item = &'declared Proof> + Clone,
    ) -> Vec<(Type, Type)> {
        let found = RefCell::new(Vec::new());
        for ty in declared {
            // Only what the walk meets is kept: the type it makes is `ty` again.
            let _walked = ty.replaced(&|part| {
                if let Type::Projection {
                    trait_ref,
                    associated,
                } = part
                    && self.erased_projection(trait_ref, associated).is_some()
                {
                    let instantiated =
                        substituted(part, &instantiation.params, &instantiation.arguments);
                    if let Some(known) = self.selected_associated(&instantiated, proofs.clone()) {
                        found.borrow_mut().push((instantiated, known));
                    }
                }
                None
            });
        }
        found.into_inner()
    }

    /// The type `projection`, of an associated type generic over parameters of its own, is, of
    /// the impl of the crate's one of `proofs` selects for its trait, through as many impls as
    /// give such a type in turn.
    fn selected_associated<'proof>(
        &self,
        projection: &Type,
        mut proofs: impl Iterator<Item = &'proof Proof>,
    ) -> Option<Type> {
        let Type::Projection {
            trait_ref,
            associated,
        } = projection
        else {
            return None;
        };
        let (_, trait_only, own) = self.erased_projection(trait_ref, associated)?;
        let proof = proofs.find(|proof| proof.trait_ref == trait_only)?;
        let ProofSource::Local(symbol) = proof.source else {
            return None;
        };
        let implementation = self.context.index.implementation(symbol)?;
        let value = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)?;
        let at_impl = substituted(
            &value.ty,
            &implementation.generics.params,
            &proof.type_arguments,
        );
        let known = substituted_arguments(&at_impl, &value.own_params, &own);
        // What the impl gives may be such a type of another impl, as a wrapper's is what it
        // forwards to, which the proofs of the selected impl's own bounds select.
        Some(
            self.selected_associated(&known, proof.nested.iter())
                .unwrap_or(known),
        )
    }
}

impl Lowering<'_, '_> {
    /// `value`, of `declared`, crossed toward `toward`, where it is a value of an associated type
    /// generic over parameters of its own: none where it is not one.
    pub(super) fn crossed_erased(
        &mut self,
        value: &SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let Type::Projection {
            trait_ref,
            associated,
        } = declared
        else {
            return None;
        };
        if !self.module.held_as_any(trait_ref, associated) {
            return None;
        }
        Some(match toward {
            Toward::Callee => Some(value.clone()),
            Toward::Caller => self
                .ty(&instantiation.instantiated(declared), span)
                .map(|ty| {
                    SwiftExpression::Forced(Box::new(SwiftExpression::Cast {
                        value: Box::new(value.clone()),
                        ty,
                        cast: Cast::Down,
                    }))
                }),
        })
    }
}
