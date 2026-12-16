//! Where the place a raw pointer is made of lies in the storage it is a part of, as rustc lays
//! it out, which a back end holding that storage by value gives the pointer an address by.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_ast::LitKind;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::layout::LayoutCx;
use rustc_middle::ty::{Ty, TyKind};
use rydshift_ir::coercion::PlaceWithin;

use super::super::body::BodyResolver;

impl BodyResolver<'_, '_> {
    /// Where `place` lies in what it is a part of through fields alone: a variable, or what a
    /// reference or pointer points at. `None` where a step indexes or a type is generic.
    pub(super) fn within(&self, place: ExprId) -> Option<PlaceWithin> {
        let thir = self.thir;
        let mut steps: Vec<(Ty<'_>, VariantIdx, FieldIdx)> = Vec::new();
        let mut current = place;
        let root = loop {
            match &thir[current].kind {
                ExprKind::Scope { value, .. } => current = *value,
                ExprKind::PlaceTypeAscription { source, .. }
                | ExprKind::PlaceUnwrapUnsafeBinder { source } => current = *source,
                ExprKind::Field {
                    lhs,
                    variant_index,
                    name,
                } => {
                    steps.push((thir[*lhs].ty, *variant_index, *name));
                    current = *lhs;
                }
                ExprKind::Index { .. } => return None,
                _ => break current,
            }
        };
        let tcx = self.resolver.tcx;
        let cx = LayoutCx::new(tcx, self.typing_env);
        let size = self.size_of(thir[root].ty)?;
        let layout_of = |ty: Ty<'tcx>| {
            tcx.layout_of(
                self.typing_env
                    .as_query_input(tcx.erase_and_anonymize_regions(ty)),
            )
            .ok()
        };
        let mut offset = 0u64;
        for (parent, variant, field) in steps.iter().rev() {
            let layout = tcx
                .layout_of(
                    self.typing_env
                        .as_query_input(tcx.erase_and_anonymize_regions(*parent)),
                )
                .ok()?
                .for_variant(&cx, *variant);
            offset = offset.checked_add(layout.fields.offset(field.index()).bytes())?;
        }
        Some(PlaceWithin { offset, size })
    }
}
