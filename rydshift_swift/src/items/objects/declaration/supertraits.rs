//! The witnesses of a trait object's supertraits of the crate's, in its namespace: each conforms
//! to the supertrait's protocol with the object as its `Value`, which answers the supertrait's
//! methods as it answers its own, or through its view of the value as the object of a supertrait
//! its protocol does not refine, so generic code bound by a supertrait is handed the object.

use rydshift_ir::call::TraitId;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::TraitObject;

use super::witness::Conformed;
use super::witness::generics::owner_opened;
use crate::SwiftCodegen;
use crate::items::objects::shape::{Inherited, ObjectShape, inherited_object};
use crate::swift::Declaration;

impl<'ir> SwiftCodegen<'ir> {
    /// The witness of each supertrait of the crate's that `owner`'s trait has, directly or
    /// through another, once at each of its objects.
    pub(super) fn supertrait_witnesses(
        &self,
        owner: &ObjectShape<'ir>,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut declarations = Vec::new();
        for reached in self.reached_supertrait_objects(owner, &owner_opened(owner), place)? {
            let conformed = Conformed {
                shape: &reached.shape,
                object: reached.object,
                name: reached.name,
                route: reached.route,
            };
            declarations.push(self.conformed_witness(owner, &conformed, Some(place))?);
        }
        Some(declarations)
    }

    /// The name of the witness `owner`'s namespace declares of the supertrait its trait reaches
    /// through `steps`, at the object it reaches it at.
    pub(crate) fn reached_witness_name(
        &self,
        owner: &ObjectShape<'ir>,
        steps: &[SupertraitStep],
        place: SpanId,
    ) -> Option<String> {
        let opened = owner_opened(owner);
        let mut object = opened.clone();
        let mut current: Option<ObjectShape<'ir>> = None;
        for step in steps {
            let shape = current.as_ref().unwrap_or(owner);
            let reached = shape
                .supertraits
                .iter()
                .find(|supertrait| supertrait.step == *step)
                .and_then(|supertrait| match supertrait.inherited {
                    Inherited::User(symbol) | Inherited::Viewed(symbol) => {
                        Some((supertrait, symbol))
                    }
                    Inherited::Any
                    | Inherited::Iterator
                    | Inherited::Error
                    | Inherited::Standard(_)
                    | Inherited::Held => None,
                });
            let Some((supertrait, symbol)) = reached else {
                self.error(
                    place,
                    "rydshift: a supertrait of the crate's a trait object does not hold",
                );
                return None;
            };
            let inherited = self.object_shape_at(symbol, Some(place))?;
            object = inherited_object(
                shape,
                &object,
                &inherited,
                &supertrait.trait_ref,
                &self
                    .context
                    .index
                    .trait_item(shape.symbol)?
                    .generics
                    .projections,
                &self.context.index.trait_item(symbol)?.generics.projections,
            );
            current = Some(inherited);
        }
        let symbol = current.as_ref().map_or(owner.symbol, |shape| shape.symbol);
        let found = self
            .reached_supertrait_objects(owner, &opened, place)?
            .into_iter()
            .find(|reached| reached.shape.symbol == symbol && reached.object == object);
        if found.is_none() {
            self.error(
                place,
                "rydshift: a supertrait of a trait object its namespace declares no witness of",
            );
        }
        found.map(|reached| reached.name)
    }

    /// The object `object`, of the crate's trait, is past the last view of its value as the
    /// object of a supertrait on the way `steps` take: itself where they take none.
    pub(crate) fn viewed_source(
        &self,
        object: &TraitObject,
        steps: &[SupertraitStep],
        place: SpanId,
    ) -> Option<TraitObject> {
        let TraitId::User(symbol) = object.trait_id else {
            return Some(object.clone());
        };
        let mut shape = self.object_shape_at(symbol, Some(place))?;
        let mut reached = object.clone();
        let mut viewed = object.clone();
        for step in steps {
            let Some(supertrait) = shape.supertraits.iter().find(|held| held.step == *step) else {
                break;
            };
            let symbol = match supertrait.inherited {
                Inherited::User(symbol) | Inherited::Viewed(symbol) => symbol,
                Inherited::Any
                | Inherited::Iterator
                | Inherited::Error
                | Inherited::Standard(_)
                | Inherited::Held => break,
            };
            let inherited = self.object_shape_at(symbol, Some(place))?;
            reached = inherited_object(
                &shape,
                &reached,
                &inherited,
                &supertrait.trait_ref,
                &self
                    .context
                    .index
                    .trait_item(shape.symbol)?
                    .generics
                    .projections,
                &self.context.index.trait_item(symbol)?.generics.projections,
            );
            if let Inherited::Viewed(_) = supertrait.inherited {
                viewed = reached.clone();
            }
            shape = inherited;
        }
        Some(viewed)
    }
}
