//! What a `where` clause requires of the witness of a bound: that its `Value` is the bound's
//! type, its trait's parameters the bound's arguments, and its associated types what the item's
//! projection equalities fix them to.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, ProjectionEquality, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::associated::bound_member;
use super::conversions::{Lending, Library};
use super::places::LENT;
use crate::SwiftCodegen;
use crate::swift::{Relation, Requirement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// What a `where` clause requires of `witness`, the witness of `bound`: that its `Value` is
    /// the bound's type, its trait's parameters the bound's arguments, and its associated types
    /// what `projections` fix them to.
    pub(crate) fn bound_requirements(
        &self,
        witness: &SwiftType,
        bound: &TraitRef,
        projections: &[ProjectionEquality],
        span: SpanId,
    ) -> Option<Vec<Requirement>> {
        let same = |name: &str, ty: &Type| -> Option<Requirement> {
            Some(Requirement {
                left: witness.clone().member(name, Vec::new()),
                relation: Relation::Same,
                right: self.swift_type(ty, Some(span))?,
            })
        };
        let mut requirements = vec![same("Value", &bound.self_ty)?];
        if matches!(
            bound.trait_id,
            TraitId::Std(StdTrait::PartialEq | StdTrait::PartialOrd)
        ) {
            requirements.push(same(
                "Other",
                bound.types().next().unwrap_or(&bound.self_ty),
            )?);
        }
        // What an operator takes on its right, by default its own type.
        if matches!(
            bound.trait_id,
            TraitId::Std(StdTrait::Binary(_) | StdTrait::Assign(_))
        ) {
            requirements.push(same("Rhs", bound.types().next().unwrap_or(&bound.self_ty))?);
        }
        if let Some((name, argument)) = self.library_parameter(bound, span)? {
            requirements.push(same(name, &argument)?);
        }
        // A pointer generic code holds as a callable points to that callable, as a box or a
        // borrow of a closure does: its target is the same function.
        if bound.trait_id == TraitId::Std(StdTrait::Deref)
            && let Type::Parameter(param) = &bound.self_ty
            && self.is_erased(param)
        {
            requirements.push(same("Target", &bound.self_ty)?);
        }
        // What `DerefMut` and `IndexMut` lend is a `&mut` of what the bound fixes them to borrow.
        if let Some(place) = self.lent_place(bound, projections, span)? {
            requirements.push(same(LENT, &place)?);
        }
        // A `SliceIndex` lends what it indexes as well as borrowing it: its protocol names that
        // `&mut` as `Lending`.
        if bound.trait_id == TraitId::Std(StdTrait::SliceIndex)
            && let Some(indexed) = bound.types().next()
        {
            requirements.push(same("Lending", &Lending::Mutable.of(indexed))?);
        }
        // A mutable borrow's impl of `Borrow` borrows the same type.
        if bound.trait_id == TraitId::Std(StdTrait::View(ViewTrait::BorrowMut))
            && let Some(borrowed) = bound.types().next()
        {
            requirements.push(Requirement {
                left: witness
                    .clone()
                    .member(&bound_member(0), Vec::new())
                    .member("Borrowed", Vec::new()),
                relation: Relation::Same,
                right: self.swift_type(borrowed, Some(span))?,
            });
        }
        if let TraitId::User(symbol) = bound.trait_id {
            let Some(trait_item) = self.context.index.trait_item(symbol) else {
                self.error(span, "rydshift: a bound by a trait the crate does not have");
                return None;
            };
            let params =
                trait_item.generics.params.iter().filter(|param| {
                    !param.id.is_self && matches!(param.kind, GenericParamKind::Type)
                });
            for (param, argument) in params.zip(bound.types()) {
                requirements.push(same(
                    &self.trait_parameter_name(trait_item, &param.id),
                    argument,
                )?);
            }
        }
        // A bound of a type whose impl of `Iterator` is the crate's, as an impl's method bounds
        // its own type, yields what that impl gives, which no equality need fix.
        if bound.trait_id == TraitId::Std(StdTrait::Iterator)
            && !projections.iter().any(|equality| {
                matches!(&equality.projection, Type::Projection { trait_ref, .. } if **trait_ref == *bound)
            })
            && let Some(item) = self.context.index.iterator_item(&bound.self_ty)
        {
            requirements.push(same("Item", &item)?);
        }
        for equality in projections {
            let Type::Projection {
                trait_ref,
                associated,
            } = &equality.projection
            else {
                continue;
            };
            // A double-ended iterator's items are those of its impl of `Iterator`, and a trait's
            // supertrait's those of the witness of the supertrait it holds.
            let Some(fixed) =
                self.user_supertrait_witness(bound, trait_ref, witness.clone(), &mut Vec::new())
            else {
                continue;
            };
            let trait_id = trait_ref.trait_id;
            let Some(left) = self.associated_member(fixed, trait_id, associated) else {
                self.error(
                    span,
                    "rydshift: a projection equality names no associated type of its trait",
                );
                return None;
            };
            requirements.push(Requirement {
                left,
                relation: Relation::Same,
                right: self.swift_type(&equality.value, Some(span))?,
            });
        }
        Some(requirements)
    }

    /// The associated type of `witness`, of a bound by `trait_id`, that is what the impl gives as
    /// `associated`.
    pub(crate) fn associated_member(
        &self,
        witness: SwiftType,
        trait_id: TraitId,
        associated: &AssociatedTypeId,
    ) -> Option<SwiftType> {
        let name = match (trait_id, associated) {
            (TraitId::Std(StdTrait::Iterator), AssociatedTypeId::Std(StdAssociatedType::Item))
            | (
                TraitId::Std(StdTrait::Future | StdTrait::Binary(_) | StdTrait::Unary(_)),
                AssociatedTypeId::Std(StdAssociatedType::Output),
            )
            | (
                TraitId::Std(StdTrait::IntoIterator),
                AssociatedTypeId::Std(StdAssociatedType::Item | StdAssociatedType::IntoIter),
            )
            | (TraitId::Std(StdTrait::Deref), AssociatedTypeId::Std(StdAssociatedType::Target))
            | (TraitId::Std(StdTrait::FromStr), AssociatedTypeId::Std(StdAssociatedType::Err))
            | (
                TraitId::Std(StdTrait::TryFrom | StdTrait::TryInto),
                AssociatedTypeId::Std(StdAssociatedType::Error),
            )
            | (TraitId::Std(StdTrait::ToOwned), AssociatedTypeId::Std(StdAssociatedType::Owned))
            | (
                TraitId::Std(StdTrait::Index | StdTrait::SliceIndex),
                AssociatedTypeId::Std(StdAssociatedType::Output),
            )
            | (
                TraitId::Std(StdTrait::Try),
                AssociatedTypeId::Std(StdAssociatedType::Output | StdAssociatedType::Residual),
            )
            | (
                TraitId::Std(StdTrait::Residual),
                AssociatedTypeId::Std(StdAssociatedType::TryType),
            )
            | (TraitId::User(_), AssociatedTypeId::User(_)) => self.associated_name(associated),
            (
                TraitId::Std(StdTrait::BuildHasher),
                AssociatedTypeId::Std(StdAssociatedType::Hasher),
            ) => {
                return Some(
                    witness
                        .member("Hashing", Vec::new())
                        .member("Value", Vec::new()),
                );
            }
            (TraitId::Std(_) | TraitId::User(_), AssociatedTypeId::Std(_))
            | (TraitId::Std(_), AssociatedTypeId::User(_)) => None,
        };
        Some(witness.member(&name?, Vec::new()))
    }

    /// The associated type the witness of `bound`, by a generic trait of the standard library's
    /// whose runtime protocol names its parameter, has for it, and the type it is.
    fn library_parameter(
        &self,
        bound: &TraitRef,
        span: SpanId,
    ) -> Option<Option<(&'static str, Type)>> {
        let Some((name, lending)) = Library::of(bound.trait_id).and_then(Library::parameter) else {
            return Some(None);
        };
        let Some(argument) = bound.types().next() else {
            self.error(
                span,
                "rydshift: a bound by a generic trait of the standard library's without its argument",
            );
            return None;
        };
        Some(Some((name, lending.of(argument))))
    }
}
