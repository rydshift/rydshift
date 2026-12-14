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
    fixed_by: &[ProjectionEquality],
) -> TraitObject {
    opened_object(
        inherited.symbol,
        &inherited.associated,
        &trait_ref.arguments,
        |_, member| {
            // One the child's object names too is what that object fixes.
            if matches!(member.id, ObjectMember::Associated(_))
                && let Some(fixed) = shape
                    .associated
                    .iter()
                    .find(|own| own.id == member.id)
                    .and_then(|own| own.fixed(object))
            {
                return fixed;
            }
            let inherited_ty = match &member.id {
                // What the object fixes an associated type at gives it, which it does not hold.
                ObjectMember::BoundItem(_) => Type::Never,
                ObjectMember::Parameter(position, _) => trait_ref
                    .types()
                    .nth(*position)
                    .cloned()
                    .unwrap_or(Type::Never),
                ObjectMember::Associated(associated) => {
                    let projection = Type::Projection {
                        trait_ref: Box::new(trait_ref.clone()),
                        associated: associated.clone(),
                    };
                    // What the subtrait fixes it at, or the supertrait itself, through the trait
                    // that declares the type, of the same `Self`.
                    projections
                    .iter()
                    .find(|equality| equality.projection == projection)
                    .or_else(|| {
                        fixed_by.iter().find(|equality| {
                            matches!(
                                &equality.projection,
                                Type::Projection {
                                    trait_ref: declaring,
                                    associated: fixed,
                                } if fixed == associated
                                    && matches!(declaring.self_ty, Type::Parameter(ref id) if id.is_self)
                            )
                        })
                    })
                    .map_or(projection, |equality| equality.value.clone())
                }
            };
            fixing(&inherited_ty, &shape.associated, object)
        },
    )
}
