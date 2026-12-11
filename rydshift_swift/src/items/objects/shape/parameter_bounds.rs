//! The bounds a trait object's trait, and each supertrait of the crate's its namespace declares a
//! witness of, declare of other than `Self`, as `Made: Debug` of `trait Conv<Made: Debug>`. An impl's
//! witness names the impl of each, so the object's witnesses are generic at them, which whoever
//! names a witness gives from the proofs the vtable proof carries of them
//! (`ProofSource::Vtable::reached`).

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::TraitObject;

use super::bounds::fixed_trait_ref;
use super::inherited_object;
use super::{Inherited, ObjectShape, is_self};
use crate::SwiftCodegen;
use crate::items::objects::supertrait_witness_name;
use crate::items::objects::viewed::viewed_requirement;

/// A bound of other than `Self` a trait object's witnesses are generic at the impl of.
pub(crate) struct ParameterBound {
    /// The trait that declares it.
    pub(crate) symbol: SymbolId,
    /// Its position among that trait's bounds.
    pub(crate) position: usize,
    /// The object of that trait it is reached at, at the owner's types.
    pub(crate) object: TraitObject,
    /// It at the types of that object.
    pub(crate) bound: TraitRef,
}

/// A supertrait of the crate's a trait object's namespace declares a witness of: its object at
/// the owner's types, each view of the value the owner's object reaches it through, and the name
/// of its witness.
pub(crate) struct ReachedSupertrait<'ir> {
    pub(crate) shape: ObjectShape<'ir>,
    pub(crate) object: TraitObject,
    /// The requirement of each object on the way that views the value as the next, in order.
    pub(crate) route: Vec<String>,
    pub(crate) name: String,
}

impl<'ir> SwiftCodegen<'ir> {
    /// Each supertrait of the crate's that `owner`'s trait has, directly or through another, once
    /// at each of the objects `object`, the owner's, reaches it at: those the owner's namespace
    /// declares a witness of.
    pub(crate) fn reached_supertrait_objects(
        &self,
        owner: &ObjectShape<'ir>,
        object: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<ReachedSupertrait<'ir>>> {
        let mut reached: Vec<ReachedSupertrait<'ir>> = Vec::new();
        let mut pending = Vec::new();
        self.reached_supertraits(owner, object, &[], &mut pending, place)?;
        while let Some((shape, inherited, route)) = pending.pop() {
            if reached
                .iter()
                .any(|seen| seen.shape.symbol == shape.symbol && seen.object == inherited)
            {
                continue;
            }
            self.reached_supertraits(&shape, &inherited, &route, &mut pending, place)?;
            let Some(path) = self.context.index.path(self.context.krate, shape.symbol) else {
                self.error(
                    place,
                    "rydshift: a supertrait the Swift back end cannot name",
                );
                return None;
            };
            // The same trait at other arguments is a witness of its own.
            let before = reached
                .iter()
                .filter(|seen| seen.shape.symbol == shape.symbol)
                .count();
            let name = match before {
                0 => supertrait_witness_name(&path),
                _ => format!("{}_{before}", supertrait_witness_name(&path)),
            };
            reached.push(ReachedSupertrait {
                shape,
                object: inherited,
                route,
                name,
            });
        }
        Some(reached)
    }

    /// Each supertrait of the crate's of `shape`'s trait, at the types `object`, its trait's
    /// object reached through `route`, fixes.
    fn reached_supertraits(
        &self,
        shape: &ObjectShape<'ir>,
        object: &TraitObject,
        route: &[String],
        pending: &mut Vec<(ObjectShape<'ir>, TraitObject, Vec<String>)>,
        place: SpanId,
    ) -> Option<()> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let trait_name = self.symbol_name(shape.symbol)?;
        for supertrait in &shape.supertraits {
            let (symbol, viewed) = match supertrait.inherited {
                Inherited::User(symbol) => (symbol, None),
                Inherited::Viewed(symbol) => (
                    symbol,
                    Some(viewed_requirement(&trait_name, &supertrait.witness)),
                ),
                // The standard library's are the object's own, as its formatting is.
                Inherited::Any
                | Inherited::Iterator
                | Inherited::Error
                | Inherited::Standard(_)
                | Inherited::Held => continue,
            };
            let inherited_shape = self.object_shape_at(symbol, Some(place))?;
            let inherited_trait = self.context.index.trait_item(symbol)?;
            let inherited = inherited_object(
                shape,
                object,
                &inherited_shape,
                &supertrait.trait_ref,
                &trait_item.generics.projections,
                &inherited_trait.generics.projections,
            );
            let mut stepped = route.to_vec();
            stepped.extend(viewed);
            pending.push((inherited_shape, inherited, stepped));
        }
        Some(())
    }

    /// The bounds of other than `Self` that `owner`'s trait and each supertrait its namespace
    /// declares a witness of declare, each at the types `object`, the owner's, gives it: in the
    /// order the witnesses are generic at their impls.
    pub(crate) fn parameter_bounds(
        &self,
        owner: &ObjectShape<'ir>,
        object: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<ParameterBound>> {
        let mut bounds = Vec::new();
        self.declared_parameter_bounds(owner, object, &mut bounds)?;
        for reached in self.reached_supertrait_objects(owner, object, place)? {
            self.declared_parameter_bounds(&reached.shape, &reached.object, &mut bounds)?;
        }
        Some(bounds)
    }

    fn declared_parameter_bounds(
        &self,
        shape: &ObjectShape<'ir>,
        object: &TraitObject,
        bounds: &mut Vec<ParameterBound>,
    ) -> Option<()> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if !is_self(&bound.self_ty) && self.witnessed(bound) {
                bounds.push(ParameterBound {
                    symbol: shape.symbol,
                    object: object.clone(),
                    position,
                    bound: fixed_trait_ref(shape, object, bound),
                });
            }
        }
        Some(())
    }

    /// The proof `proof`, the vtable proof of an impl for a trait object, carries of `bound`, a
    /// bound of other than `Self` at the object's types.
    pub(crate) fn reached_proof<'proof>(
        &self,
        proof: &'proof Proof,
        bound: &TraitRef,
        span: SpanId,
    ) -> Option<&'proof Proof> {
        let ProofSource::Vtable { reached, .. } = proof.source else {
            self.error(
                span,
                "rydshift: the proofs of a trait object's parameters' bounds of other than a vtable proof",
            );
            return None;
        };
        let found = proof
            .nested
            .get(reached..)
            .and_then(|proofs| proofs.iter().find(|proved| proved.trait_ref == *bound));
        if found.is_none() {
            self.error(
                span,
                "rydshift: a trait object's vtable proof without the impl of a bound its trait declares of other than `Self`",
            );
        }
        found
    }
}
