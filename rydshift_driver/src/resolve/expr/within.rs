//! Where the place a raw pointer is made of lies in the storage it is a part of, as rustc lays
//! it out, which a back end holding that storage by value gives the pointer an address by.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_ast::LitKind;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::layout::LayoutCx;
use rustc_middle::ty::{Ty, TyKind};
use rydshift_ir::coercion::PlaceWithin;

use super::super::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The size of a value of `ty`, as rustc lays it out: `None` where it is generic.
    pub(in crate::resolve) fn size_of(&self, ty: Ty<'tcx>) -> Option<u64> {
        let tcx = self.resolver.tcx;
        Some(
            tcx.layout_of(
                self.typing_env
                    .as_query_input(tcx.erase_and_anonymize_regions(ty)),
            )
            .ok()?
            .size
            .bytes(),
        )
    }

    /// Where `place` lies in what it is a part of through fields and constant indexes of arrays:
    /// a variable, or what a reference or pointer points at. `None` where a step indexes by what
    /// only running computes, or a type is generic.
    pub(in crate::resolve) fn within(&self, place: ExprId) -> Option<PlaceWithin> {
        let thir = self.thir;
        let mut steps: Vec<Step<'tcx>> = Vec::new();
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
                    steps.push(Step::Field(thir[*lhs].ty, *variant_index, *name));
                    current = *lhs;
                }
                ExprKind::Index { lhs, index } => {
                    let TyKind::Array(element, _) = thir[*lhs].ty.kind() else {
                        return None;
                    };
                    steps.push(Step::Element(*element, self.constant_index(*index)?));
                    current = *lhs;
                }
                ExprKind::Deref { arg } if let Some(borrowed) = self.reborrowed(*arg) => {
                    current = borrowed;
                }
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
        for step in steps.iter().rev() {
            let within = match step {
                Step::Field(parent, variant, field) => layout_of(*parent)?
                    .for_variant(&cx, *variant)
                    .fields
                    .offset(field.index())
                    .bytes(),
                // An array's elements lie one after another, each its size apart.
                Step::Element(element, index) => {
                    layout_of(*element)?.size.bytes().checked_mul(*index)?
                }
            };
            offset = offset.checked_add(within)?;
        }
        Some(PlaceWithin { offset, size })
    }

    /// Whether `place` is a field of something, or an element of an array.
    pub(super) fn is_part(&self, place: ExprId) -> bool {
        match &self.thir[place].kind {
            ExprKind::Scope { value, .. } => self.is_part(*value),
            ExprKind::PlaceTypeAscription { source, .. }
            | ExprKind::PlaceUnwrapUnsafeBinder { source } => self.is_part(*source),
            ExprKind::Field { .. } => true,
            ExprKind::Index { lhs, .. } => matches!(self.thir[*lhs].ty.kind(), TyKind::Array(..)),
            ExprKind::Deref { arg } => self.reborrowed(*arg).is_some_and(|place| self.is_part(place)),
            _ => false,
        }
    }

    /// The place `reference` borrows where it is a borrow, as the reborrow `&*&place` that
    /// coercing a reference argument makes: what it refers to is that place.
    fn reborrowed(&self, reference: ExprId) -> Option<ExprId> {
        match &self.thir[reference].kind {
            ExprKind::Scope { value, .. } => self.reborrowed(*value),
            ExprKind::Borrow { arg, .. } => Some(*arg),
            _ => None,
        }
    }

    /// The index `index` is where it is a constant written in the body.
    fn constant_index(&self, index: ExprId) -> Option<u64> {
        let thir = self.thir;
        match &thir[index].kind {
            ExprKind::Scope { value, .. } => self.constant_index(*value),
            ExprKind::Literal { lit, neg: false } => match lit.node {
                LitKind::Int(value, _) => u64::try_from(value.get()).ok(),
                _ => None,
            },
            _ => None,
        }
    }
}

/// A step from what a place is a part of to the place.
enum Step<'tcx> {
    /// A field of a variant of a struct, an enum or a tuple.
    Field(Ty<'tcx>, VariantIdx, FieldIdx),
    /// The element of an array of these at a constant index.
    Element(Ty<'tcx>, u64),
}
