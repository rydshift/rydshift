//! What the witness of an impl gives of a value of an associated type generic over parameters of
//! its own, which generic code holds as `Any` (`traits/erased_associated/`): its glue and the
//! witness of each of the type's bounds, generic at the type's arguments, of the type the impl
//! writes or takes by default, read at them.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::{AssociatedTypeDeclaration, Impl};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{StdAssociatedType, Type};

use super::super::traits::erased_associated::{
    erased_bound_requirement, erased_glue_requirement, erased_item_requirement, item_trait, placed,
};
use crate::SwiftCodegen;
use crate::drops::glues::{HeldGlue, drop_glue_parameter};
use crate::runtime::Runtime;
use crate::swift::{Declaration, Expression, Statement};

impl SwiftCodegen<'_> {
    /// The requirements the witness of `implementation` meets for `declaration`, its trait's
    /// associated type generic over parameters of its own, named `name`.
    pub(super) fn erased_associated_members(
        &self,
        implementation: &Impl,
        declaration: &AssociatedTypeDeclaration,
        name: &str,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let Some(value) = implementation
            .associated_types
            .iter()
            .find(|value| value.id == declaration.id)
        else {
            self.error(
                place,
                "rydshift: a trait impl without an associated type its trait declares",
            );
            return None;
        };
        // A bound the type declares of its own parameters that names the trait's names what the
        // impl gives the trait.
        let Some(trait_ref) = &implementation.trait_ref else {
            self.error(place, "rydshift: an associated type of an impl of no trait");
            return None;
        };
        let mut own_bounds = Vec::new();
        for bound in &declaration.own_bounds {
            let Some(instantiated) = self.instantiated_trait_ref(trait_ref, bound) else {
                self.error(
                    place,
                    "rydshift: a bound by a trait the crate does not have",
                );
                return None;
            };
            own_bounds.push(instantiated);
        }
        let generics = self.erased_generics(&declaration.own_params, &own_bounds);
        // The bounds of the type's own parameters are handed past the impl's, as the proofs of
        // its bounds name them.
        let offset = implementation.generics.bounds.len();
        let ty = placed(&value.ty, &value.own_params);
        let outer_glues = self.held_glues.replace({
            let mut glues = self.held_glues.borrow().clone();
            glues.extend(generics.params.iter().map(|param| {
                (
                    param.id.clone(),
                    HeldGlue::Kind(drop_glue_parameter(&param.id)),
                )
            }));
            glues
        });
        let outer_bounds = self.bounds.replace({
            let mut bounds = self.bounds.borrow().clone();
            bounds.extend(
                generics
                    .bounds
                    .iter()
                    .cloned()
                    .enumerate()
                    .map(|(position, bound)| (offset.saturating_add(position), bound)),
            );
            bounds
        });
        let members = self
            .with_erased_consts(&[&declaration.own_params, &value.own_params], || {
                self.erased_values(declaration, &generics, (name, &ty, value), offset, place)
            });
        self.held_glues.replace(outer_glues);
        self.bounds.replace(outer_bounds);
        members
    }

    fn erased_values(
        &self,
        declaration: &AssociatedTypeDeclaration,
        generics: &rydshift_ir::generics::Generics,
        (name, ty, value): (&str, &Type, &rydshift_ir::item::AssociatedTypeValue),
        offset: usize,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let glue = self.drop_glue_type(ty, place)?;
        let mut members = vec![Self::erased_requirement(
            erased_glue_requirement(name),
            self.erased_witnesses(generics, offset, None, place)?,
            Runtime::DropGlue.ty(Vec::new()),
            Some(vec![Statement::Return(Some(Expression::Metatype(glue)))]),
        )];
        for (position, bound) in declaration.bounds.iter().enumerate() {
            let Some(protocol) = self.erased_bound_protocol(bound, place)? else {
                continue;
            };
            let Some(proof) = value.proofs.get(position) else {
                self.error(
                    place,
                    "rydshift: a trait impl without the proof of a bound its associated type declares",
                );
                return None;
            };
            let proof = proof.map_types(&|part| placed(part, &value.own_params));
            // What the proof's layouts need of the type's own parameters the use hands.
            let required = self.erased_required(declaration);
            let outer_required = self.required.replace(required.clone());
            let witness = self.witness_type(&proof, place);
            self.required.replace(outer_required);
            let witness = witness?;
            members.push(Self::erased_requirement(
                erased_bound_requirement(name, position),
                self.erased_witnesses(generics, offset, Some(&required), place)?,
                protocol,
                Some(vec![Statement::Return(Some(Expression::Metatype(witness)))]),
            ));
            if let Some(trait_id) = item_trait(bound.trait_id) {
                // The item is the impl's of `Iterator`, which an iterator trait refines.
                let Some(given) = std::iter::once(&proof)
                    .chain(proof.supertraits.iter())
                    .find(|given| given.trait_ref.trait_id == TraitId::Std(trait_id))
                else {
                    self.error(
                        place,
                        "rydshift: the proof of an iterator trait without its impl of `Iterator`",
                    );
                    return None;
                };
                let glue = self.given_glue(given, StdAssociatedType::Item, place)?;
                members.push(Self::erased_requirement(
                    erased_item_requirement(name, position),
                    self.erased_witnesses(generics, offset, None, place)?,
                    Runtime::DropGlue.ty(Vec::new()),
                    Some(vec![Statement::Return(Some(Expression::Metatype(glue)))]),
                ));
            }
        }
        Some(members)
    }
}
