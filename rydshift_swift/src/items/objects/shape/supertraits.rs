//! The supertraits a trait object holds: its formatting, the objects of its supertraits of the
//! crate's, and `Any`, `Iterator` and `Error` of the standard library's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::{Formatted, Inherited, ObjectAssociated, ObjectMember, ObjectSupertrait, ShapeRefusal};
use crate::SwiftCodegen;
use crate::witnesses::associated::bound_member;

/// What a trait object holds of its trait's supertraits.
pub(super) struct HeldSupertraits {
    pub(super) supertraits: Vec<ObjectSupertrait>,
    /// The supertraits whose impl the object's witness names: those of the crate's whose own
    /// object has a witness.
    pub(super) witnessed: Vec<TraitRef>,
    pub(super) formats: Vec<Formatted>,
    /// Whether `Error` is a supertrait, directly or through one of the crate's.
    pub(super) errors: bool,
}

/// Adds `formatted` to `formats` once.
fn add_format(formats: &mut Vec<Formatted>, formatted: Formatted) {
    if !formats.contains(&formatted) {
        formats.push(formatted);
    }
}

impl SwiftCodegen<'_> {
    /// What a trait object of `trait_item` holds of its supertraits, the `Item` of an `Iterator`
    /// one added to `associated`.
    pub(super) fn held_supertraits(
        &self,
        trait_item: &Trait,
        associated: &mut Vec<ObjectAssociated>,
    ) -> Result<HeldSupertraits, ShapeRefusal> {
        use ShapeRefusal::{Internal, Unsupported};
        let mut held = HeldSupertraits {
            supertraits: Vec::new(),
            witnessed: Vec::new(),
            formats: Vec::new(),
            errors: false,
        };
        for supertrait in &trait_item.supertraits {
            if !self.witnessed(supertrait) {
                continue;
            }
            if let Some(formatted) = Formatted::of(supertrait.trait_id) {
                add_format(&mut held.formats, formatted);
                continue;
            }
            let Some(index) = trait_item
                .generics
                .bounds
                .iter()
                .position(|bound| bound == supertrait)
            else {
                return Err(Internal(
                    "rydshift: a supertrait of a trait object's trait that is not one of its bounds",
                ));
            };
            let inherited = match supertrait.trait_id {
                TraitId::Std(StdTrait::Any) => Inherited::Any,
                TraitId::Std(StdTrait::Iterator) => {
                    let id = AssociatedTypeId::Std(StdAssociatedType::Item);
                    if !associated
                        .iter()
                        .any(|member| member.id == ObjectMember::Associated(id.clone()))
                    {
                        let mut name = "Item".to_owned();
                        while associated.iter().any(|member| member.name == name) {
                            name.insert_str(0, "Iterator");
                        }
                        // What the trait binds the item to, where it does.
                        let projection = Type::Projection {
                            trait_ref: Box::new(supertrait.clone()),
                            associated: id.clone(),
                        };
                        let bound = trait_item
                            .generics
                            .projections
                            .iter()
                            .find(|equality| equality.projection == projection)
                            .map(|equality| equality.value.clone());
                        associated.push(ObjectAssociated {
                            id: ObjectMember::Associated(id),
                            name,
                            needs_drop: true,
                            witness_path: vec![bound_member(index), "Item".to_owned()],
                            bound,
                        });
                    }
                    Inherited::Iterator
                }
                // An error is written both ways, which the object holds as its own formatting.
                TraitId::Std(StdTrait::Error) => {
                    add_format(&mut held.formats, Formatted::Display);
                    add_format(&mut held.formats, Formatted::Debug);
                    held.errors = true;
                    Inherited::Error
                }
                TraitId::User(inherited) => {
                    let inherited_shape = self.object_shape(inherited)?;
                    for formatted in inherited_shape.formats.iter().copied() {
                        add_format(&mut held.formats, formatted);
                    }
                    held.errors |= inherited_shape.errors;
                    // The witness of a supertrait whose associated types are bound is generic at
                    // their witnesses, which only an object of its own trait is handed.
                    if inherited_shape.complete
                        && self
                            .object_associated_bounds(&inherited_shape)
                            .is_some_and(|bounds| bounds.is_empty())
                    {
                        held.witnessed.push(supertrait.clone());
                    }
                    Inherited::User(inherited)
                }
                TraitId::Std(_) => {
                    return Err(Unsupported(
                        "a trait object of a trait with a supertrait of the standard library's",
                    ));
                }
            };
            held.supertraits.push(ObjectSupertrait {
                inherited,
                witness: bound_member(index),
                trait_ref: supertrait.clone(),
            });
        }
        Ok(held)
    }
}
