//! Where the place a raw pointer is made of lies in the storage it is a part of, as rustc lays
//! it out, which a back end holding that storage by value gives the pointer an address by.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_ast::LitKind;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::layout::LayoutCx;
use rustc_middle::ty::{Ty, TyKind, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::coercion::{HandedPart, HandedWithin, PlaceWithin};
use rydshift_ir::symbol::SpanId;

use super::super::body::BodyResolver;
use crate::resolve::layouts::DemandKind;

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
        let (root, steps) = self.steps(place)?;
        self.laid_within(root, &steps)
    }

    /// Where what `steps` lead to from a `root` lies in it: `None` where a type is generic.
    pub(in crate::resolve) fn laid_within(
        &self,
        root: Ty<'tcx>,
        steps: &[Step<'tcx>],
    ) -> Option<PlaceWithin> {
        let cx = LayoutCx::new(self.resolver.tcx, self.typing_env);
        let size = self.size_of(root)?;
        let mut offset = 0u64;
        for step in steps {
            offset = offset.checked_add(self.laid_step(&cx, step)?)?;
        }
        Some(PlaceWithin { offset, size })
    }

    /// Where `place` lies in what it is a part of where that is of a generic type: by the
    /// layouts a site of the item hands, that of what it is a part of first, then that of each
    /// step whose type is generic. A step whose type is known is laid out here.
    pub(in crate::resolve) fn handed_within(
        &self,
        place: ExprId,
        span: Span,
    ) -> Option<HandedWithin> {
        let (root, steps) = self.steps(place)?;
        self.handed_steps(root, &steps, span)
    }

    /// Where what `steps` lead to from a `root` of a generic type lies in it, as `handed_within`
    /// says it.
    pub(in crate::resolve) fn handed_steps(
        &self,
        root: Ty<'tcx>,
        steps: &[Step<'tcx>],
        span: Span,
    ) -> Option<HandedWithin> {
        if !self.resolver.makes_addresses() || !root.has_param() {
            return None;
        }
        let cx = LayoutCx::new(self.resolver.tcx, self.typing_env);
        let mut handed = vec![root];
        let mut parts = Vec::new();
        for step in steps {
            let generic = match step {
                Step::Field(parent, ..) => *parent,
                Step::Element(element, _) => *element,
            };
            if !generic.has_param() {
                parts.push(HandedPart::Laid(self.laid_step(&cx, step)?));
                continue;
            }
            let layout = handed.len();
            handed.push(generic);
            parts.push(match step {
                Step::Field(_, variant, field) => HandedPart::Field {
                    layout,
                    variant: variant.index(),
                    field: field.index(),
                },
                Step::Element(_, index) => HandedPart::Element {
                    layout,
                    index: *index,
                },
            });
        }
        let site = self
            .resolver
            .layout_site(self.owner, span, DemandKind::Standard(handed));
        Some(HandedWithin { site, parts })
    }

    /// What `place` is a part of, with the steps from it to `place`, the first from it.
    pub(in crate::resolve) fn steps(&self, place: ExprId) -> Option<(Ty<'tcx>, Vec<Step<'tcx>>)> {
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
                    // A part of an element of a slice is measured from the element.
                    let TyKind::Array(element, _) = thir[*lhs].ty.kind() else {
                        if steps.is_empty() {
                            return None;
                        }
                        break current;
                    };
                    if self.sliced_indexes.contains_key(&current) {
                        if steps.is_empty() {
                            return None;
                        }
                        break current;
                    }
                    steps.push(Step::Element(*element, self.constant_index(*index)?));
                    current = *lhs;
                }
                ExprKind::Deref { arg } if let Some(borrowed) = self.reborrowed(*arg) => {
                    current = borrowed;
                }
                _ => break current,
            }
        };
        steps.reverse();
        Some((thir[root].ty, steps))
    }

    /// The bytes `step` is into what it steps into, where its types are known.
    fn laid_step(&self, cx: &LayoutCx<'tcx>, step: &Step<'tcx>) -> Option<u64> {
        let tcx = self.resolver.tcx;
        let layout_of = |ty: Ty<'tcx>| {
            tcx.layout_of(
                self.typing_env
                    .as_query_input(tcx.erase_and_anonymize_regions(ty)),
            )
            .ok()
        };
        match step {
            Step::Field(parent, variant, field) => Some(
                layout_of(*parent)?
                    .for_variant(cx, *variant)
                    .fields
                    .offset(field.index())
                    .bytes(),
            ),
            // An array's elements lie one after another, each its size apart.
            Step::Element(element, index) => layout_of(*element)?.size.bytes().checked_mul(*index),
        }
    }

    /// Records where `place`, a part of something a borrow at `at` borrows, lies in it: as rustc
    /// lays it out, or by the layouts the item is handed where its type is generic.
    pub(in crate::resolve) fn record_borrowed_part(
        &mut self,
        place: ExprId,
        at: SpanId,
        span: Span,
    ) {
        if !self.is_part(place) {
            if self.thir[place].ty.is_array()
                && let Some(size) = self.size_of(self.thir[place].ty)
            {
                self.borrowed_arrays
                    .push(rydshift_ir::body::BorrowedArray { span: at, size });
            }
            return;
        }
        if let Some(within) = self.within(place) {
            self.placed_borrows
                .push(rydshift_ir::body::PlacedBorrow { span: at, within });
        } else if let Some(within) = self.handed_within(place, span) {
            self.handed_borrows
                .push(rydshift_ir::body::HandedBorrow { span: at, within });
        }
    }

    /// Whether `place` is a field of something, or an element of an array.
    pub(super) fn is_part(&self, place: ExprId) -> bool {
        match &self.thir[place].kind {
            ExprKind::Scope { value, .. } => self.is_part(*value),
            ExprKind::PlaceTypeAscription { source, .. }
            | ExprKind::PlaceUnwrapUnsafeBinder { source } => self.is_part(*source),
            ExprKind::Field { .. } => true,
            ExprKind::Index { lhs, .. } => matches!(self.thir[*lhs].ty.kind(), TyKind::Array(..)),
            ExprKind::Deref { arg } => self
                .reborrowed(*arg)
                .is_some_and(|place| self.is_part(place)),
            _ => false,
        }
    }

    /// Notes each array that `place`, which a borrow is made of, `mutable` or shared, indexes by
    /// what only running computes: it is indexed as the slice of its elements, `(&array)[..][i]`,
    /// whose elements lie where a back end places a slice's.
    pub(in crate::resolve) fn note_sliced(&mut self, place: ExprId, mutable: bool) {
        if !self.resolver.makes_addresses() {
            return;
        }
        let thir = self.thir;
        let mut current = place;
        loop {
            match &thir[current].kind {
                ExprKind::Scope { value, .. } => current = *value,
                ExprKind::PlaceTypeAscription { source, .. }
                | ExprKind::PlaceUnwrapUnsafeBinder { source } => current = *source,
                ExprKind::Field { lhs, .. } => current = *lhs,
                ExprKind::Index { lhs, index } => {
                    let array = thir[*lhs].ty;
                    if matches!(array.kind(), TyKind::Array(..))
                        && !array.has_param()
                        && self.constant_index(*index).is_none()
                    {
                        self.sliced_indexes.insert(current, mutable);
                    }
                    current = *lhs;
                }
                _ => return,
            }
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
#[derive(Clone, Copy)]
pub(in crate::resolve) enum Step<'tcx> {
    /// A field of a variant of a struct, an enum or a tuple.
    Field(Ty<'tcx>, VariantIdx, FieldIdx),
    /// The element of an array of these at a constant index.
    Element(Ty<'tcx>, u64),
}
