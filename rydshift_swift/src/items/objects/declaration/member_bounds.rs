//! The witnesses of the bounds a trait declares on its associated types and its parameters, which
//! a requirement of its object's protocol names where it writes a type that needs one, as
//! `Listed<Self::Bag>` of `struct Listed<C: IntoIterator>`: each an associated type of the
//! protocol, which each conformer gives as the witness of the impl it calls does.

use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::super::shape::{Inherited, ObjectShape, fixing, inherited_object};
use crate::SwiftCodegen;
use crate::swift::{Declaration, Type as SwiftType};
use crate::witnesses::associated::{associated_bound_member, bound_member};

/// A bound of an associated type or a parameter of an object's trait, at the object's own
/// associated types.
pub(super) struct MemberBound {
    /// The protocol's associated type that is its witness.
    member: String,
    bound: TraitRef,
    projections: Vec<ProjectionEquality>,
    /// The members of the impl's witness that name the impl's witness of it.
    witness_path: Vec<String>,
}

impl<'ir> SwiftCodegen<'ir> {
    /// The bounds of the associated types and the parameters of `shape`'s trait a protocol names
    /// a witness of, at `opened`, the object of the protocol's own associated types.
    pub(super) fn object_member_bounds(
        &self,
        shape: &ObjectShape<'ir>,
        opened: &TraitObject,
    ) -> Option<Vec<MemberBound>> {
        let fixed = |ty: &Type| fixing(ty, shape.symbol, &shape.associated, opened);
        let at_object = |equality: &ProjectionEquality| ProjectionEquality {
            projection: fixed(&equality.projection),
            value: fixed(&equality.value),
        };
        let mut members = Vec::new();
        for bound in self.object_associated_bounds(shape)? {
            let associated = shape.associated.get(bound.associated)?;
            let mut witness_path = associated.witness_path.clone();
            let named = witness_path.pop()?;
            witness_path.push(associated_bound_member(&named, bound.position));
            members.push(MemberBound {
                member: associated_bound_member(&associated.name, bound.position),
                bound: bound.bound.map_types(fixed),
                projections: bound.projections.iter().map(at_object).collect(),
                witness_path,
            });
        }
        for named in self.named_parameter_bounds(shape)? {
            members.push(MemberBound {
                member: named.member,
                bound: named.bound.map_types(fixed),
                projections: named.projections.into_iter().map(at_object).collect(),
                witness_path: vec![bound_member(named.position)],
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

    /// The bounds the objects' protocols `shape`'s refines name a witness of, each with that
    /// witness, at `opened`, the object of the protocol's own associated types.
    pub(super) fn supertrait_member_witnesses(
        &self,
        shape: &ObjectShape<'ir>,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<(TraitRef, SwiftType)>> {
        let mut witnesses = Vec::new();
        for supertrait in &shape.supertraits {
            let Inherited::User(symbol) = supertrait.inherited else {
                continue;
            };
            let inherited = self.object_shape_at(symbol, Some(place))?;
            let object = inherited_object(
                shape,
                opened,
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
            let bounds = self.object_member_bounds(&inherited, &object)?;
            witnesses.extend(Self::member_bound_witnesses(&bounds));
            witnesses.extend(self.supertrait_member_witnesses(&inherited, &object, place)?);
        }
        Some(witnesses)
    }

    /// Runs `making` where a projection by a bound `inherited`, a supertrait's object at `opened`,
    /// names a witness of is by that one, whatever the trait that extends it names of its own.
    pub(super) fn within_supertrait<Made>(
        &self,
        inherited: &ObjectShape<'ir>,
        opened: &TraitObject,
        place: SpanId,
        making: impl FnOnce() -> Made,
    ) -> Option<Made> {
        let bounds = self.object_member_bounds(inherited, opened)?;
        let mut witnesses = Self::member_bound_witnesses(&bounds);
        witnesses.extend(self.supertrait_member_witnesses(inherited, opened, place)?);
        witnesses.extend(self.object_member_witnesses.borrow().iter().cloned());
        Some(self.with_member_witnesses(witnesses, making))
    }

    /// Runs `making` where a projection by each bound of `witnesses` is its witness there.
    pub(in crate::items::objects) fn with_member_witnesses<Made>(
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
