//! A parent object at the types its child object fixes.

use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::types::{TraitObject, Type};

use super::{ObjectMember, ObjectShape, fixing, opened_object};

/// The object of a user supertrait at the types the child `object` fixes.
pub(crate) fn inherited_object(
    shape: &ObjectShape<'_>,
    object: &TraitObject,
    inherited: &ObjectShape<'_>,
    trait_ref: &TraitRef,
    projections: &[ProjectionEquality],
) -> TraitObject {
    opened_object(inherited.symbol, &inherited.associated, |_, member| {
        let inherited_ty = match &member.id {
            ObjectMember::Parameter(position, _) => trait_ref
                .arguments
                .get(*position)
                .cloned()
                .unwrap_or(Type::Never),
            ObjectMember::Associated(associated) => {
                let projection = Type::Projection {
                    trait_ref: Box::new(trait_ref.clone()),
                    associated: associated.clone(),
                };
                projections
                    .iter()
                    .find(|equality| equality.projection == projection)
                    .map_or(projection, |equality| equality.value.clone())
            }
        };
        fixing(&inherited_ty, shape.symbol, &shape.associated, object)
    })
}
