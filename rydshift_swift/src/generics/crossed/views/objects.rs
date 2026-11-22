//! The registrations, for a bound of the crate's of a parameter handed a view, of what a converted
//! forwarder crosses between the form the impl giving a crossed object holds a type as and the one
//! the impl proving the bound of the object's method holds it as, where that is neither the
//! caller's nor the giving impl's (`objects/conversions.rs`): composed through the caller's. And
//! the same for the objects each supertrait of the crate's gives, whose impl, where it holds its
//! own type otherwise than the caller, has it and what the bounds of those objects' methods name
//! crossed to and from the caller's as the bound's impl has.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::{Instantiation, Toward};
use super::element_of;
use crate::body::Lowering;
use crate::generics::handed::iterated::objects::conversions::Proved;
use crate::swift::Statement;
use crate::types::yielded;

impl Lowering<'_, '_> {
    /// The registrations, to `out`, of what a converted forwarder crosses for the objects
    /// `trait_item`'s methods give as `implementation`, holding its types as `within` does, gives
    /// them, by `proof`, its proof at the caller's types.
    pub(super) fn registered_objects(
        &mut self,
        trait_item: &Trait,
        (implementation, within): (&Impl, &Instantiation),
        proof: &Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for converted in
            self.module
                .object_conversions(trait_item, (implementation, within), proof, span)?
        {
            match &converted.proved {
                // The caller's form, whose crossing to and from the giving impl's is registered.
                Proved::Caller { .. } => {}
                Proved::Impl {
                    ty,
                    within: proving,
                } => {
                    for toward in [Toward::Caller, Toward::Callee] {
                        self.registered_composed(
                            (&converted.ty, within),
                            (ty, proving),
                            toward,
                            span,
                            out,
                        )?;
                    }
                }
            }
        }
        Some(())
    }

    /// The registrations, to `out`, for the objects each supertrait of the crate's of the trait
    /// `trait_id` gives, by its proof among those `proof`, the trait's proof at the caller's types,
    /// carries, and for those of each of its own supertraits.
    pub(super) fn registered_supertraits(
        &mut self,
        trait_id: TraitId,
        proof: &Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let TraitId::User(symbol) = trait_id else {
            return Some(());
        };
        let Some(trait_item) = self.module.context.index.trait_item(symbol) else {
            self.module
                .error(span, "rydshift: a trait the crate does not have");
            return None;
        };
        for (_, bound) in self.module.forwarded_supertraits(trait_item) {
            let TraitId::User(symbol) = bound.trait_id else {
                continue;
            };
            let Some(supertrait) = self.module.context.index.trait_item(symbol) else {
                self.module
                    .error(span, "rydshift: a trait the crate does not have");
                return None;
            };
            // A supertrait the proof carries nothing of has the slots of its objects report it.
            let Some(inherited) = proof
                .supertraits
                .iter()
                .find(|held| held.trait_ref.trait_id == bound.trait_id)
            else {
                continue;
            };
            self.registered_inherited(supertrait, inherited, span, out)?;
            self.registered_supertraits(bound.trait_id, inherited, span, out)?;
        }
        Some(())
    }

    /// The registrations, to `out`, for the objects `supertrait` gives, proved by `inherited` at
    /// the caller's types, where its impl holds its own type otherwise than the caller: of what
    /// crosses it, and what the bounds of those objects' methods name so, to and from the caller's,
    /// and of what a converted forwarder crosses between that impl's forms and those of the impls
    /// proving the bounds.
    fn registered_inherited(
        &mut self,
        supertrait: &Trait,
        inherited: &Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        // Only an object whose methods have bounds of their own has slots written at the impl.
        if !self
            .module
            .forwarded_objects(supertrait)
            .iter()
            .any(|object| self.module.object_bounded(object.trait_id))
        {
            return Some(());
        }
        // A bound the caller is handed holds its types as the caller does.
        let ProofSource::Local(symbol) = inherited.source else {
            return Some(());
        };
        let Some(inherited_impl) = self.module.context.index.implementation(symbol) else {
            self.module
                .error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let Some((inherited_within, _)) =
            self.module
                .impl_instantiation(inherited_impl, &inherited.type_arguments, span)?
        else {
            return Some(());
        };
        let mut crossed = Vec::new();
        if self
            .module
            .held_otherwise(&inherited_impl.self_ty, &inherited_within)
        {
            crossed.push(inherited_impl.self_ty.clone());
            if let Some(item) = yielded(&inherited_impl.self_ty) {
                let element = element_of(&item);
                if self.module.held_otherwise(element, &inherited_within) {
                    crossed.push(element.clone());
                }
            }
        }
        crossed.extend(self.module.object_bound_members(
            supertrait,
            inherited_impl,
            &inherited_within,
        ));
        for ty in &crossed {
            for toward in [Toward::Callee, Toward::Caller] {
                self.registered_once(ty, &inherited_within, toward, span, out)?;
            }
        }
        self.registered_objects(
            supertrait,
            (inherited_impl, &inherited_within),
            inherited,
            span,
            out,
        )
    }

    /// The registration, to `out`, of what crosses a value of `declared` toward `toward`, where
    /// the two types it crosses between differ and nothing registered the crossing of them yet.
    fn registered_once(
        &mut self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let (from, to) = self.sides(declared, instantiation, toward, span)?;
        if from != to && !self.module.crossing_recorded(&from, &to) {
            out.push(self.registration(declared, instantiation, toward, span)?);
        }
        Some(())
    }

    /// The registration, to `out`, of what crosses a value of `ty`, of `within`'s terms, between
    /// the giving impl's form and the proving impl's form of `proved`, of `proving`'s terms,
    /// through the caller's: toward the proving impl where `toward` is the caller, back where it
    /// is the callee. None where the proving impl's form is the giving impl's or the caller's,
    /// whose crossing is registered, or where the crossing is registered already.
    fn registered_composed(
        &mut self,
        (ty, within): (&Type, &Instantiation),
        (proved, proving): (&Type, &Instantiation),
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let (given, caller) = self.sides(ty, within, Toward::Caller, span)?;
        let proved_form = self.module.callee_type(proved, proving, span)?;
        if proved_form == given || proved_form == caller {
            return Some(());
        }
        let (from, to) = match toward {
            Toward::Caller => (&given, &proved_form),
            Toward::Callee => (&proved_form, &given),
        };
        if self.module.crossing_recorded(from, to) {
            return Some(());
        }
        out.push(self.composed_registration((ty, within), (proved, proving), toward, span)?);
        Some(())
    }
}
