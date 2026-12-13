//! The form of what a witness lends: generic code holds a `&mut` of a type parameter or a projection
//! as a `MutRef`, and code that names the type as that type's own `&mut`, the object of one the
//! runtime changes in place and the `MutSlice` of a slice (`borrow/GenericPlaces.swift`).

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::place_projection;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::places::{generic, lent_projection};
use crate::SwiftCodegen;
use crate::runtime::{LendingName, Runtime};
use crate::swift::{Argument, Expression as SwiftExpression, Type as SwiftType};
use crate::types::mutable_reference_is_object;

impl SwiftCodegen<'_> {
    /// `lent`, what the witness `proof` selects lends, as the code being written holds it: the
    /// `MutRef` of its place where a bound lends a type parameter or a projection, which the
    /// bound's witness lends in the form of the type the caller has.
    pub(crate) fn lent_by_bound(
        &self,
        lent: SwiftExpression,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !matches!(
            proof.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        ) {
            return Some(lent);
        }
        let Some(projection) = lent_projection(&proof.trait_ref) else {
            return Some(lent);
        };
        let held = self.pinned_projection(&projection).unwrap_or(projection);
        if !generic(&held) {
            return Some(lent);
        }
        Some(
            Runtime::Lending(LendingName::GenericPlaces)
                .value()
                .member("place")
                .call_with(vec![
                    Argument::unlabelled(lent),
                    Argument {
                        label: Some("of".to_owned()),
                        value: SwiftExpression::Metatype(self.swift_type(&held, Some(span))?),
                    },
                ]),
        )
    }

    /// `witness`, of `implementation`, the impl `proof` selects, lending as code that names what it
    /// lends holds that: an impl that lends a `&mut` of a type parameter or a projection lends a
    /// `MutRef`.
    pub(super) fn lent_as_known(
        &self,
        witness: SwiftType,
        implementation: &Impl,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let (object, slice) = match proof.trait_ref.trait_id {
            TraitId::Std(StdTrait::DerefMut) => (LendingName::ObjectLent, LendingName::SliceLent),
            TraitId::Std(StdTrait::IndexMut) => (
                LendingName::IndexedObjectLent,
                LendingName::IndexedSliceLent,
            ),
            TraitId::Std(_) | TraitId::User(_) => return Some(witness),
        };
        let equalities = &implementation.generics.projections;
        let fixed = |projection: &Type| {
            equalities
                .iter()
                .find(|equality| equality.projection == *projection)
                .map(|equality| &equality.value)
        };
        let Some(own) = implementation
            .trait_ref
            .as_ref()
            .and_then(place_projection)
            .and_then(|projection| fixed(&projection))
        else {
            return Some(witness);
        };
        if !generic(fixed(own).unwrap_or(own)) {
            return Some(witness);
        }
        let Some(mut target) = place_projection(&proof.trait_ref) else {
            return Some(witness);
        };
        while let Some(known) = self.known_projection(&target) {
            if known == target {
                break;
            }
            target = known;
        }
        let (adapter, held) = if let Type::Slice(element) = &target {
            (slice, &**element)
        } else if mutable_reference_is_object(&target) {
            (object, &target)
        } else {
            return Some(witness);
        };
        Some(Runtime::Lending(adapter).ty(vec![witness, self.swift_type(held, Some(span))?]))
    }
}
