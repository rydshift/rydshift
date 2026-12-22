//! The addresses of pointers to slices of values Swift holds by value: each pointer is the
//! `MutSlice` of the elements, which lie where what holds them does, at their index times the
//! size of an element the driver hands (`RawPointers.Elements`).

use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use super::place_addresses::UNPLACED;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The Swift type of the elements of `pointee`, a slice, and the type of the layout at
    /// `position` of those `layouts` hands, which they lie as. Generic code is handed none, and
    /// is refused.
    fn elements(
        &self,
        pointee: &Type,
        layouts: Option<LayoutSite>,
        position: usize,
        span: SpanId,
    ) -> Option<(SwiftType, SwiftType)> {
        let Type::Slice(element) = pointee else {
            self.error(span, "rydshift: the elements of a pointer to no slice");
            return None;
        };
        self.context.addresses.borrow_mut().read(pointee);
        self.laid_elements(element, layouts, position, span)
    }

    /// The Swift type of `element` and the type of the layout at `position` of those `layouts`
    /// hands, which a row of them lies as.
    fn laid_elements(
        &self,
        element: &Type,
        layouts: Option<LayoutSite>,
        position: usize,
        span: SpanId,
    ) -> Option<(SwiftType, SwiftType)> {
        let Some(site) = layouts else {
            self.error(span, UNPLACED);
            return None;
        };
        let Some(layout) = self.site_layouts(site, span)?.get(position) else {
            self.error(span, "rydshift: a type handed on by a site that hands none");
            return None;
        };
        Some((
            self.swift_type(element, Some(span))?,
            self.layout_kind(layout, span)?,
        ))
    }

    /// The runtime's kind of pointers to `pointee`, a slice whose elements lie as the layout at
    /// `position` of those `layouts` hands.
    pub(crate) fn elements_kind(
        &self,
        pointee: &Type,
        layouts: Option<LayoutSite>,
        position: usize,
        span: SpanId,
    ) -> Option<SwiftType> {
        let (element, kind) = self.elements(pointee, layouts, position, span)?;
        Some(
            Runtime::RawPointers
                .ty(Vec::new())
                .member("Elements", vec![element, kind]),
        )
    }

    /// The address of `value`, a pointer to the slice `pointee`, as a `usize`.
    pub(crate) fn elements_address(
        &self,
        value: SwiftExpression,
        pointee: &Type,
        (layouts, position): (Option<LayoutSite>, usize),
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let kind = self.elements_kind(pointee, layouts, position, span)?;
        Some(
            SwiftExpression::TypeName(kind)
                .member("address")
                .call(vec![value]),
        )
    }

    /// Whether the pointers `left` and `right` to the slice `pointee` are the same: the same
    /// address and length.
    pub(crate) fn elements_same(
        &self,
        (left, right): (SwiftExpression, SwiftExpression),
        pointee: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let kind = self.elements_kind(pointee, layouts, 0, span)?;
        Some(
            SwiftExpression::TypeName(kind)
                .member("same")
                .call(vec![left, right]),
        )
    }

    /// `fmt::Pointer` of a reference to the slice `pointee` that keeps where its elements lie.
    pub(crate) fn slice_referenced(
        &self,
        pointee: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let (element, kind) = self.elements(pointee, layouts, 0, span)?;
        Some(
            Runtime::RawPointers
                .ty(Vec::new())
                .member("SliceReferenced", vec![element, kind]),
        )
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `as_ptr` of `receiver`, whose elements the crate reads the addresses of pointers to: the
    /// place of the first element of its `MutSlice`, laid out as the layout `site` hands, or
    /// where that would lie where it has none.
    pub(crate) fn placed_elements_pointer(
        &mut self,
        receiver: &'ir Expression,
        element: &Type,
        site: LayoutSite,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (laid, kind) = self.module.laid_elements(element, Some(site), 0, span)?;
        let row = self.row_source(receiver, element, span, out)?;
        Some(
            SwiftExpression::TypeName(
                Runtime::RawPointers
                    .ty(Vec::new())
                    .member("Elements", vec![laid, kind]),
            )
            .member("first")
            .call(vec![row]),
        )
    }
}
