//! What the standard library's impls that an impl's bounds select fix their associated types at.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{IsRigid, TraitRef as RustTraitRef, Ty, Unnormalized};
use rydshift_ir::generics::ProjectionEquality;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::ProofCx;
use crate::resolve::Resolver;
use crate::resolve::selection::type_key;

/// How far the bounds of associated types are followed: a trait whose associated type is bound by
/// the trait itself, at a larger type each time, never ends.
const NESTED_BOUNDS: usize = 4;

/// What each trait of the standard library's that the trait `impl_id` implements is bound by,
/// through its supertraits and the bounds of its associated types, fixes its associated types at
/// for the impl's type: `<str as ToOwned>::Owned` of an impl for `str` of a trait bound by
/// `ToOwned`. The record of the impl holds those of its bounds, whose types name them.
pub(in crate::resolve) fn fixed_by_standard_impls(
    resolver: &Resolver<'_>,
    impl_id: LocalDefId,
) -> Vec<ProjectionEquality> {
    let Some(implemented) = resolver.tcx.impl_opt_trait_ref(impl_id) else {
        return Vec::new();
    };
    ProofCx::new(resolver, impl_id.to_def_id())
        .standard_equalities(implemented.instantiate_identity().skip_normalization())
}

impl<'tcx> ProofCx<'_, 'tcx> {
    fn standard_equalities(&self, implemented: RustTraitRef<'tcx>) -> Vec<ProjectionEquality> {
        let tcx = self.resolver.tcx;
        let span = tcx.def_span(self.owner);
        let mut equalities = Vec::new();
        let mut pending = vec![(implemented, NESTED_BOUNDS)];
        let mut seen = vec![type_key(tcx, implemented)];
        while let Some((current, depth)) = pending.pop() {
            let standard = !self.resolver.is_user(current.def_id);
            let mut reached: Vec<_> = self
                .record_supertraits(current)
                .into_iter()
                .map(|supertrait| (supertrait, depth))
                .collect();
            for associated in tcx.associated_items(current.def_id).in_definition_order() {
                if associated.is_impl_trait_in_trait()
                    || tcx.def_kind(associated.def_id) != DefKind::AssocTy
                    || !tcx.generics_of(associated.def_id).own_params.is_empty()
                {
                    continue;
                }
                let projection =
                    Ty::new_projection(tcx, IsRigid::No, associated.def_id, current.args);
                let Ok(value) = tcx.try_normalize_erasing_regions(
                    self.typing_env,
                    Unnormalized::new_wip(projection),
                ) else {
                    self.resolver.error(
                        span,
                        "rydshift: an associated type of a bound this impl meets has no type",
                    );
                    continue;
                };
                if let Some(deeper) = depth.checked_sub(1) {
                    reached.extend(
                        self.associated_runtime_clauses(associated.def_id, current.args)
                            .into_iter()
                            .flat_map(|(_, bound, _)| {
                                [
                                    (bound, deeper),
                                    (bound.with_replaced_self_ty(tcx, value), deeper),
                                ]
                            }),
                    );
                }
                // A projection nothing fixes is named as it is.
                if !standard || type_key(tcx, value) == type_key(tcx, projection) {
                    continue;
                }
                let Some(named) =
                    StdAssociatedType::parse(tcx.item_name(associated.def_id).as_str())
                else {
                    continue;
                };
                let value = self.resolver.resolve_type(value, span);
                for written in [current, self.normalized(current)] {
                    let Some(trait_ref) = self.resolver.resolve_trait_ref(written, span) else {
                        continue;
                    };
                    let projection = Type::Projection {
                        trait_ref: Box::new(trait_ref),
                        associated: AssociatedTypeId::Std(named),
                    };
                    if !equalities
                        .iter()
                        .any(|known: &ProjectionEquality| known.projection == projection)
                    {
                        equalities.push(ProjectionEquality {
                            projection,
                            value: value.clone(),
                        });
                    }
                }
            }
            for (next, depth) in reached {
                let key = type_key(tcx, next);
                if !seen.contains(&key) {
                    seen.push(key);
                    pending.push((next, depth));
                }
            }
        }
        equalities
    }
}
