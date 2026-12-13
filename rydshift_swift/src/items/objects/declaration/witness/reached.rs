//! What a trait object's witness names of a bound of its trait that the object's namespace or
//! the witness's generics give: a supertrait of the crate's, whose witness the namespace declares
//! at the object it is reached at, and a bound of other than `Self`, whose impl the witness is
//! handed.

use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::SpanId;

use super::Conformed;
use super::generics::{owner_opened, parameter_bound_generic};
use crate::SwiftCodegen;
use crate::items::objects::shape::{Inherited, ObjectShape, ParameterBound, inherited_object};
use crate::swift::{Declaration, Type as SwiftType};
use crate::witnesses::associated::bound_member;

impl<'ir> SwiftCodegen<'ir> {
    /// The member `conformed`'s witness declares of `bound`, at `position` among its trait's,
    /// where it is a supertrait of the crate's or one of other than `Self`.
    pub(super) fn reached_bound_member(
        &self,
        owner: &ObjectShape<'ir>,
        conformed: &Conformed<'_, 'ir>,
        (position, bound): (usize, &TraitRef),
        parameters: &[ParameterBound],
        place: SpanId,
    ) -> Option<Option<Declaration>> {
        let shape = conformed.shape;
        if let Some(supertrait) = shape
            .supertraits
            .iter()
            .find(|supertrait| supertrait.trait_ref == *bound)
            && let Inherited::User(symbol) | Inherited::Viewed(symbol) = supertrait.inherited
        {
            let inherited_shape = self.object_shape_at(symbol, Some(place))?;
            let object = inherited_object(
                shape,
                &conformed.object,
                &inherited_shape,
                &supertrait.trait_ref,
                &self
                    .context
                    .index
                    .trait_item(shape.symbol)?
                    .generics
                    .projections,
                &self.context.index.trait_item(symbol)?.generics.projections,
            );
            let reached = self.reached_supertrait_objects(owner, &owner_opened(owner), place)?;
            let Some(witness) = reached
                .iter()
                .find(|reached| reached.shape.symbol == symbol && reached.object == object)
            else {
                self.error(
                    place,
                    "rydshift: a supertrait of a trait object its namespace declares no witness of",
                );
                return None;
            };
            let (generics, _) = self.object_witness_generics(owner, place)?;
            return Some(Some(Declaration::TypeAlias {
                name: bound_member(position),
                ty: SwiftType::Named {
                    path: vec![witness.name.clone()],
                    arguments: generics
                        .iter()
                        .map(|generic| SwiftType::named(&generic.name, &[]))
                        .collect(),
                },
            }));
        }
        // A bound of other than `Self` is the impl the witness is handed of it.
        Some(
            parameters
                .iter()
                .find(|reached| {
                    reached.symbol == shape.symbol
                        && reached.position == position
                        && reached.object == conformed.object
                })
                .map(|reached| Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: SwiftType::named(&parameter_bound_generic(reached.generic), &[]),
                }),
        )
    }
}
