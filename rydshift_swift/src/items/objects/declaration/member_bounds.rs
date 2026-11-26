//! The witnesses of the bounds a trait declares on its associated types, which a requirement of
//! its object's protocol names where it writes a type that needs one, as `Listed<Self::Bag>` of
//! `struct Listed<C: IntoIterator>`: each an associated type of the protocol, which each conformer
//! gives as the witness of the impl it calls does.

use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::super::shape::{ObjectShape, fixing};
use crate::SwiftCodegen;
use crate::swift::{Declaration, Type as SwiftType};
use crate::witnesses::associated::associated_bound_member;

/// A bound of an associated type of an object's trait, at the object's own associated types.
pub(super) struct MemberBound {
    /// The protocol's associated type that is its witness.
    member: String,
    bound: TraitRef,
    projections: Vec<ProjectionEquality>,
    /// The members of the impl's witness that name the impl's witness of it.
    witness_path: Vec<String>,
}

impl<'ir> SwiftCodegen<'ir> {
    /// The bounds of the associated types of `shape`'s trait a protocol names a witness of, at
    /// `opened`, the object of the protocol's own associated types.
    pub(super) fn object_member_bounds(
        &self,
        shape: &ObjectShape<'ir>,
        opened: &TraitObject,
    ) -> Option<Vec<MemberBound>> {
        let fixed = |ty: &Type| fixing(ty, shape.symbol, &shape.associated, opened);
        let mut members = Vec::new();
        for bound in self.object_associated_bounds(shape)? {
            // A bound by a protocol of Swift's is one the type itself conforms to.
            if self.direct_protocol(bound.bound.trait_id).is_some() {
                continue;
            }
            let associated = shape.associated.get(bound.associated)?;
            let mut witness_path = associated.witness_path.clone();
            let named = witness_path.pop()?;
            witness_path.push(associated_bound_member(&named, bound.position));
            members.push(MemberBound {
                member: associated_bound_member(&associated.name, bound.position),
                bound: bound.bound.map_types(fixed),
                projections: bound
                    .projections
                    .iter()
                    .map(|equality| ProjectionEquality {
                        projection: fixed(&equality.projection),
                        value: fixed(&equality.value),
                    })
                    .collect(),
                witness_path,
            });
        }
        Some(members)
    }

    /// The protocol's associated type of each of `bounds`.
    pub(super) fn member_bound_declarations(
        &self,
        bounds: &[MemberBound],
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        bounds
            .iter()
            .map(|bound| {
                self.bound_declaration(
                    bound.member.clone(),
                    &bound.bound,
                    &bound.projections,
                    place,
                )
            })
            .collect()
    }

    /// What a conformer whose impl's witness is `witness` gives as each of `bounds`.
    pub(super) fn member_bound_aliases(
        bounds: &[MemberBound],
        witness: &SwiftType,
    ) -> Vec<Declaration> {
        bounds
            .iter()
            .map(|bound| Declaration::TypeAlias {
                name: bound.member.clone(),
                ty: bound
                    .witness_path
                    .iter()
                    .fold(witness.clone(), |ty, member| ty.member(member, Vec::new())),
            })
            .collect()
    }

    /// Each of `bounds` with the protocol's witness of it.
    pub(super) fn member_bound_witnesses(bounds: &[MemberBound]) -> Vec<(TraitRef, SwiftType)> {
        bounds
            .iter()
            .map(|bound| {
                (
                    bound.bound.clone(),
                    SwiftType::Conforming.member(&bound.member, Vec::new()),
                )
            })
            .collect()
    }

    /// Runs `making` where a projection by each bound of `witnesses` is its witness there.
    pub(super) fn with_member_witnesses<Made>(
        &self,
        witnesses: Vec<(TraitRef, SwiftType)>,
        making: impl FnOnce() -> Made,
    ) -> Made {
        let previous = self.object_member_witnesses.replace(witnesses);
        let made = making();
        self.object_member_witnesses.replace(previous);
        made
    }
}
