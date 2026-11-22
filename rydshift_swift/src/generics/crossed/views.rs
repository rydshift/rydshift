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
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::{Held, Instantiation, Toward};
use crate::body::Lowering;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::yielded;

mod objects;
pub(crate) mod recorded;

/// Whether the code that hands a view of an iterator of the caller's registers what views a new
/// one, which the witness of a bound of the parameter that makes one, or that meets a trait of the
/// crate's by the caller's impl, reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Remade {
    Never,
    Registered,
}

/// The type an iterator's `item` is of, or the element a reference to one is of, which the
/// elements an `AsRef<[T]>` of the iterator gives are.
fn element_of(item: &Type) -> &Type {
    match item {
        Type::Reference { pointee, .. } => pointee.as_ref(),
        Type::Parameter(_)
        | Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => item,
    }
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
                    item,
                    remade: Remade::Registered,
                } => {
                    let declared = Type::Parameter(stand_in.param.clone());
                    out.push(self.registration(&declared, instantiation, Toward::Callee, span)?);
                    self.registered_elements(item, instantiation, span, out)?;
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

    /// The registrations, to `out`, of what crosses each way an iterator's `item`, of
    /// `instantiation`'s terms, or the element a reference to one is of, which the elements an
    /// `AsRef<[T]>` of the iterator gives are, where the callee holds it otherwise.
    fn registered_elements(
        &mut self,
        item: &Type,
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let element = element_of(item);
        if self.module.held_otherwise(element, instantiation) {
            for toward in [Toward::Callee, Toward::Caller] {
                out.push(self.registration(element, instantiation, toward, span)?);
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
        let fixed: Vec<(&AssociatedTypeId, &Type)> = generics
            .iter()
            .flat_map(|held| &held.projections)
            .filter_map(|equality| {
                if let Type::Projection {
                    trait_ref,
                    associated,
                } = &equality.projection
                    && **trait_ref == *bound
                {
                    Some((associated, &equality.value))
                } else {
                    None
                }
            })
            .collect();
        let named: Vec<&Type> = bound
            .types()
            .chain(fixed.iter().map(|(_, value)| *value))
            .collect();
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
        self.registered_impl(bound, &fixed, proof, instantiation, span, out)?;
        self.registered_supertraits(bound.trait_id, proof, span, out)
    }

    /// The registrations, to `out`, for `bound`, a bound of the crate's of a parameter handed a
    /// view, proved by `proof` at the caller's types, where its impl holds the caller's iterator
    /// otherwise: of what crosses it, each type a bound of an object's method names so, and each
    /// type the bound names or `fixed` fixes an associated type of at, to and from the impl.
    fn registered_impl(
        &mut self,
        bound: &TraitRef,
        fixed: &[(&AssociatedTypeId, &Type)],
        proof: &Proof,
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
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
            if let Some(item) = yielded(&implementation.self_ty) {
                self.registered_elements(&item, &within, span, out)?;
            }
        }
        // What the bound of a method of an object the trait's methods give names beside the type
        // it bounds, which a converted forwarder crosses between the impl's form and the caller's.
        if let TraitId::User(symbol) = bound.trait_id {
            let Some(trait_item) = self.module.context.index.trait_item(symbol) else {
                self.module
                    .error(span, "rydshift: a trait the crate does not have");
                return None;
            };
            for member in self
                .module
                .object_bound_members(trait_item, implementation, &within)
            {
                for toward in [Toward::Callee, Toward::Caller] {
                    out.push(self.registration(&member, &within, toward, span)?);
                }
            }
            self.registered_objects(trait_item, (implementation, &within), proof, span, out)?;
        }
        // Each type the bound names that the callee holds otherwise crosses to and from what the
        // impl holds it as, which the impl's witness names it as, through the caller's.
        let Some(trait_ref) = implementation.trait_ref.as_ref() else {
            self.module
                .error(span, "rydshift: a trait impl without its trait");
            return None;
        };
        let mut matched: Vec<(&Type, &Type)> = bound.types().zip(trait_ref.types()).collect();
        for (id, value) in fixed {
            let Some(declared) = implementation
                .associated_types
                .iter()
                .find(|declared| declared.id == **id)
            else {
                self.module.error(
                    span,
                    "rydshift: a trait impl without an associated type its trait declares",
                );
                return None;
            };
            matched.push((value, &declared.ty));
        }
        for (ty, implemented) in matched {
            if !self.module.held_otherwise(ty, instantiation) {
                continue;
            }
            for toward in [Toward::Callee, Toward::Caller] {
                out.push(self.composed_registration(
                    (ty, instantiation),
                    (implemented, &within),
                    toward,
                    span,
                )?);
            }
        }
        Some(())
    }

    /// The registration of what crosses a value of `ty`, a type of `instantiation`'s callee,
    /// between the callee and the impl that holds it as `implemented`, of `within`'s terms,
    /// through the caller: toward the impl where `toward` is the caller, back where it is the
    /// callee.
    fn composed_registration(
        &mut self,
        (ty, instantiation): (&Type, &Instantiation),
        (implemented, within): (&Type, &Instantiation),
        toward: Toward,
        span: SpanId,
    ) -> Option<Statement> {
        let (held, _) = self.sides(ty, instantiation, Toward::Caller, span)?;
        let (_, impl_held) = self.sides(implemented, within, Toward::Callee, span)?;
        let (first, second, from, to) = match toward {
            Toward::Caller => (
                self.placed_crossing(ty, instantiation, Toward::Caller, span)?,
                self.placed_crossing(implemented, within, Toward::Callee, span)?,
                held,
                impl_held,
            ),
            Toward::Callee => (
                self.placed_crossing(implemented, within, Toward::Caller, span)?,
                self.placed_crossing(ty, instantiation, Toward::Callee, span)?,
                impl_held,
                held,
            ),
        };
        self.module.record_crossing(&from, &to);
        let name = self.fresh("crossing");
        let composed = SwiftExpression::Closure {
            params: vec![(name.clone(), from.clone())],
            throws: None,
            output: to.clone(),
            body: vec![Statement::Return(Some(
                second.call(vec![first.call(vec![SwiftExpression::name(&name)])]),
            ))],
        };
        Some(Statement::Expression(
            SwiftExpression::TypeName(Runtime::Viewed(Viewed::CrossedViews).ty(Vec::new()))
                .member("register")
                .call(vec![
                    SwiftExpression::Metatype(from),
                    SwiftExpression::Metatype(to),
                    composed,
                ]),
        ))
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
        self.module.record_crossing(&from, &to);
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
