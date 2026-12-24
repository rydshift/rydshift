//! The members of a witness of a supertrait of an object's trait: each of its types, at what the
//! object fixes it, with the glue that drops it.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Conformed;
use super::generics::{
    associated_drop_generic, associated_drop_implementation, owner_associated, owner_member_index,
};
use crate::SwiftCodegen;
use crate::items::objects::shape::{ObjectAssociated, ObjectMember, ObjectShape};
use crate::swift::{Declaration, Type as SwiftType};

/// The member of a supertrait's glue, and the type of what it drops.
pub(super) type SupertraitGlue = (ObjectMember, SwiftType);

impl<'ir> SwiftCodegen<'ir> {
    /// The members of the supertrait type `associated` of `conformed`'s trait, in the witness for
    /// the object of `owner`'s trait, and the glue that drops it, with its member, where it has
    /// any.
    pub(super) fn supertrait_member(
        &self,
        owner: &ObjectShape<'ir>,
        conformed: &Conformed<'_, 'ir>,
        associated: &ObjectAssociated,
        span: Option<SpanId>,
        place: SpanId,
    ) -> Option<(Vec<Declaration>, Option<SupertraitGlue>)> {
        let mut members = Vec::new();
        let mut glue = None;
        // A supertrait's type is what the object fixes it at, dropped by the glue of that.
        let Some(fixed) = associated.fixed(&conformed.object) else {
            self.error(
                place,
                "rydshift: a supertrait of a trait object leaves a type open",
            );
            return None;
        };
        // One the owner's trait takes as a parameter it erases is what the owner's protocol
        // writes, as its bound by this supertrait requires.
        let erased = owner_member_index(owner, &fixed)
            .and_then(|index| owner.associated.get(index))
            .and_then(|member| match &member.id {
                ObjectMember::Parameter(_, parameter)
                    if self.erased_trait_parameters(owner).contains(parameter) =>
                {
                    Some(parameter.clone())
                }
                ObjectMember::Parameter(..)
                | ObjectMember::Associated(_)
                | ObjectMember::BoundItem(_) => None,
            });
        let ty = match erased {
            Some(parameter) => {
                self.in_trait_scope(owner, || self.swift_type(&Type::Parameter(parameter), span))?
            }
            None => self.swift_type(&fixed, span)?,
        };
        members.push(Declaration::TypeAlias {
            name: associated.name.clone(),
            ty,
        });
        if associated.needs_drop {
            let dropping = match owner_associated(owner, &fixed) {
                Some(index) => SwiftType::named(&associated_drop_generic(index), &[]),
                None => self.drop_glue_type(&fixed, place)?,
            };
            glue = Some((associated.id.clone(), dropping.clone()));
            members.push(associated_drop_implementation(&associated.name, dropping));
        }
        Some((members, glue))
    }
}
