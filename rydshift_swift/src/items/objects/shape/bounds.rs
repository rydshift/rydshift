//! The bounds a trait declares on its associated types, which a trait object's witness of the
//! trait names: each is a type the witness is generic at, which whoever names the witness gives
//! from the proofs the object's vtable proof carries, in the order the trait declares them.

use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::types::{TraitObject, Type};

use super::{ObjectMember, ObjectShape, fixing};
use crate::SwiftCodegen;
use crate::drops::projected::associated::BoundDrop;
use crate::swift::Type as SwiftType;
use rydshift_ir::symbol::SpanId;

/// A bound an associated type of a trait object's trait declares, which the impl's witness names.
pub(crate) struct AssociatedBound<'ir> {
    /// The associated type's position among the object's.
    pub(crate) associated: usize,
    /// The bound's position among the associated type's.
    pub(crate) position: usize,
    /// The bound's proof's position among those the vtable proof carries.
    pub(crate) proved: usize,
    pub(crate) bound: &'ir TraitRef,
    pub(crate) projections: &'ir [ProjectionEquality],
}

impl<'ir> SwiftCodegen<'ir> {
    /// The bounds of the associated types of `shape`'s trait, those a witness names.
    pub(crate) fn object_associated_bounds(
        &self,
        shape: &ObjectShape<'ir>,
    ) -> Option<Vec<AssociatedBound<'ir>>> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let mut bounds = Vec::new();
        let mut proved = 0usize;
        for declared in trait_item
            .associated_types
            .iter()
            .filter(|declared| !declared.requires_sized_self)
        {
            let associated = shape.associated.iter().position(|associated| {
                matches!(&associated.id, ObjectMember::Associated(id) if *id == declared.id)
            });
            for (position, bound) in declared.bounds.iter().enumerate() {
                if let Some(associated) = associated
                    && self.witnessed(bound)
                {
                    bounds.push(AssociatedBound {
                        associated,
                        position,
                        proved,
                        bound,
                        projections: &declared.projections,
                    });
                }
                proved = proved.checked_add(1)?;
            }
        }
        Some(bounds)
    }

    /// `bound`, of an associated type of `shape`'s trait, at the types `object` fixes, the trait
    /// object itself where it names `Self`, and what its projections fix at the same.
    pub(crate) fn fixed_object_bound(
        &self,
        shape: &ObjectShape<'_>,
        object: &TraitObject,
        bound: &AssociatedBound<'_>,
    ) -> (TraitRef, Vec<ProjectionEquality>) {
        let projections = bound
            .projections
            .iter()
            .map(|equality| fixed_equality(shape, object, equality))
            .collect();
        (fixed_trait_ref(shape, object, bound.bound), projections)
    }
}

/// `equality`, which `shape`'s trait declares, at the types `object` fixes.
pub(super) fn fixed_equality(
    shape: &ObjectShape<'_>,
    object: &TraitObject,
    equality: &ProjectionEquality,
) -> ProjectionEquality {
    ProjectionEquality {
        projection: fixed_at_object(shape, object, &equality.projection),
        value: fixed_at_object(shape, object, &equality.value),
    }
}

/// `bound`, which `shape`'s trait declares, at the types `object` fixes, the trait object itself
/// where it names `Self`.
pub(crate) fn fixed_trait_ref(
    shape: &ObjectShape<'_>,
    object: &TraitObject,
    bound: &TraitRef,
) -> TraitRef {
    TraitRef {
        trait_id: bound.trait_id,
        self_ty: fixed_at_object(shape, object, &bound.self_ty),
        arguments: bound
            .arguments
            .iter()
            .map(|argument| argument.map_type(|ty| fixed_at_object(shape, object, ty)))
            .collect(),
    }
}

/// `ty`, which `shape`'s trait names, at the types `object` fixes, the trait object itself where
/// it names `Self`.
pub(super) fn fixed_at_object(shape: &ObjectShape<'_>, object: &TraitObject, ty: &Type) -> Type {
    fixing(ty, shape.symbol, &shape.associated, object).replaced(&|part| match part {
        Type::Parameter(parameter) if parameter.is_self => {
            Some(Type::TraitObject(Box::new(object.clone())))
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::TraitObject(_)
        | Type::Host(_) => None,
    })
}

impl SwiftCodegen<'_> {
    /// What `bound`, of an associated type of `shape`'s trait, gives that the trait's protocol
    /// asks the witness to drop, of the bound's witness `witness`.
    pub(crate) fn object_bound_drops(
        &self,
        shape: &ObjectShape<'_>,
        bound: &AssociatedBound<'_>,
        witness: &SwiftType,
        place: SpanId,
    ) -> Option<Vec<BoundDrop>> {
        let Some(associated) = shape.associated.get(bound.associated) else {
            self.error(
                place,
                "rydshift: a bound of an associated type a trait object does not name",
            );
            return None;
        };
        Some(self.associated_bound_drops(
            &associated.name,
            bound.position,
            bound.bound,
            bound.projections,
            witness,
            place,
        ))
    }
}
