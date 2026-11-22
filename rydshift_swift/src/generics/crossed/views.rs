//! What the code that hands generic code the view of an iterator of the caller's registers, where
//! the witness of a bound of the parameter views a new iterator of the caller's, as `Default`'s
//! does, or meets a trait of the crate's by the caller's impl
//! (`items/traits/forwarder/viewed.rs`): what views a new iterator of the caller's as the callee
//! holds it, and, where that impl holds its `Self` otherwise than the caller does, what crosses
//! the caller's iterator to the impl and back (`iter/CrossedViews.swift`). Each is keyed by the
//! two types it crosses between, which decide how it crosses.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{Generics, TraitRef};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Held, Instantiation, Toward};
use crate::body::Lowering;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{Expression as SwiftExpression, Statement};

/// Whether the code that hands a view of an iterator of the caller's registers what views a new
/// one, which the witness of a bound of the parameter that makes one, or that meets a trait of the
/// crate's by the caller's impl, reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Remade {
    Never,
    Registered,
}

impl Lowering<'_, '_> {
    /// The registrations, to `out`, of what views a new iterator of the caller's for each
    /// parameter `instantiation` hands a view for whose bounds make one, and, for each bound of
    /// the crate's among those of `generics` of such a parameter, of what crosses each type the
    /// bound names otherwise than the caller holds it, and of what crosses the caller's iterator
    /// to and from the impl among `proofs` that meets it, where the impl holds it otherwise.
    pub(crate) fn registered_views(
        &mut self,
        instantiation: &Instantiation,
        (generics, proofs): (&[&Generics], &[Proof]),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for stand_in in &instantiation.stand_ins {
            match &stand_in.held {
                Held::Iterator {
                    remade: Remade::Never,
                    ..
                } => {}
                Held::Iterator {
                    remade: Remade::Registered,
                    ..
                } => {
                    let declared = Type::Parameter(stand_in.param.clone());
                    out.push(self.registration(&declared, instantiation, Toward::Callee, span)?);
                    for bound in generics
                        .iter()
                        .flat_map(|held| &held.bounds)
                        .filter(|bound| {
                            bound.self_ty == declared && matches!(bound.trait_id, TraitId::User(_))
                        })
                    {
                        self.registered_bound(bound, (generics, proofs), instantiation, span, out)?;
                    }
                }
                Held::Impl { within, .. } => {
                    self.registered_views(within, (&[], &[]), span, out)?
                }
            }
        }
        Some(())
    }

    /// The registrations, to `out`, for `bound`, a bound of the crate's of a parameter handed a
    /// view: of what crosses each type it hands its trait, or fixes an associated type of at,
    /// among the projections of `generics`, that the callee holds otherwise, each way; and of
    /// what crosses the caller's iterator to and from the impl among `proofs` that meets it,
    /// where that impl holds it otherwise.
    fn registered_bound(
        &mut self,
        bound: &TraitRef,
        (generics, proofs): (&[&Generics], &[Proof]),
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let fixed = generics
            .iter()
            .flat_map(|held| &held.projections)
            .filter(|equality| {
                matches!(&equality.projection, Type::Projection { trait_ref, .. } if **trait_ref == *bound)
            })
            .map(|equality| &equality.value);
        let named: Vec<&Type> = bound.arguments.iter().chain(fixed).collect();
        for ty in named {
            if !self.module.held_otherwise(ty, instantiation) {
                continue;
            }
            for toward in [Toward::Callee, Toward::Caller] {
                out.push(self.registration(ty, instantiation, toward, span)?);
            }
        }
        let handed = instantiation.instantiated(&bound.self_ty);
        let Some(proof) = proofs.iter().find(|proof| {
            proof.trait_ref.trait_id == bound.trait_id && proof.trait_ref.self_ty == handed
        }) else {
            self.module.error(
                span,
                "rydshift: a view of an iterator handed without the proof of a bound of the crate's on it",
            );
            return None;
        };
        // A bound the caller is handed holds the iterator as the caller does.
        let ProofSource::Local(symbol) = proof.source else {
            return Some(());
        };
        let Some(implementation) = self.module.context.index.implementation(symbol) else {
            self.module
                .error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let Some((within, _)) =
            self.module
                .impl_instantiation(implementation, &proof.type_arguments, span)?
        else {
            return Some(());
        };
        if self.module.held_otherwise(&implementation.self_ty, &within) {
            for toward in [Toward::Callee, Toward::Caller] {
                out.push(self.registration(&implementation.self_ty, &within, toward, span)?);
            }
        }
        Some(())
    }

    /// The registration of what crosses a value of `declared` toward `toward`, by the types it
    /// crosses between.
    fn registration(
        &mut self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<Statement> {
        let (from, to) = self.sides(declared, instantiation, toward, span)?;
        let crossing = self.placed_crossing(declared, instantiation, toward, span)?;
        Some(Statement::Expression(
            SwiftExpression::TypeName(Runtime::Viewed(Viewed::CrossedViews).ty(Vec::new()))
                .member("register")
                .call(vec![
                    SwiftExpression::Metatype(from),
                    SwiftExpression::Metatype(to),
                    crossing,
                ]),
        ))
    }
}
