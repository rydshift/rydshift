//! Where a place lies in what it is a part of: as rustc laid it out, or, where their types are
//! generic, by the layouts the item is handed (`rydshift_ir::coercion::HandedWithin`), which the
//! runtime reads the offsets of fields and the sizes of elements out of.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::body::{BoundWithin, ElementLayout, HandedBytes, HandedLayout, LaidElements};
use rydshift_ir::coercion::{HandedPart, PlaceWithin};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::addressed::generic_pointee;

/// Where a place lies in what it is a part of.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Within {
    Laid(PlaceWithin),
    /// By the layouts handed for the borrow at this span.
    Handed(SpanId),
}

impl From<BoundWithin> for Within {
    fn from(within: BoundWithin) -> Self {
        match within {
            BoundWithin::Laid(laid) => Self::Laid(laid),
            BoundWithin::Handed(span) => Self::Handed(span),
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// Where the place the borrow at `span` borrows lies within what it is a part of.
    pub(crate) fn place_within(&self, span: SpanId) -> Option<Within> {
        let body = self.body.get()?;
        body.borrow_within(span)
            .map(Within::Laid)
            .or_else(|| body.handed_within(span).map(|_| Within::Handed(span)))
    }

    /// `within`, laid out by rustc, or else where the borrow at `span` lies by what is handed.
    pub(crate) fn laid_or_handed(
        &self,
        within: Option<PlaceWithin>,
        span: SpanId,
    ) -> Option<Within> {
        within.map(Within::Laid).or_else(|| self.place_within(span))
    }

    /// The bytes into what it is a part of the place lies, a `bigint`.
    pub(crate) fn within_offset(&self, within: Within) -> Option<JsExpression<'a>> {
        let span = match within {
            Within::Laid(laid) => return Some(self.js.bigint(&laid.offset.to_string())),
            Within::Handed(span) => span,
        };
        let handed = self.body.get()?.handed_within(span)?;
        let mut layouts: Vec<Option<JsExpression<'a>>> = self
            .site_layouts(Some(handed.site), span)
            .into_iter()
            .map(Some)
            .collect();
        let mut laid = 0u64;
        let mut offset: Option<JsExpression<'a>> = None;
        for part in &handed.parts {
            let step = match *part {
                HandedPart::Laid(bytes) => {
                    laid = laid.checked_add(bytes)?;
                    continue;
                }
                HandedPart::Field {
                    layout,
                    variant,
                    field,
                } => self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "handedField"),
                    [
                        layouts.get_mut(layout)?.take()?,
                        self.js.number(f64::from(u32::try_from(variant).ok()?)),
                        self.js.number(f64::from(u32::try_from(field).ok()?)),
                    ],
                ),
                HandedPart::Element { layout, index } => self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "handedElement"),
                    [
                        layouts.get_mut(layout)?.take()?,
                        self.js.bigint(&index.to_string()),
                    ],
                ),
            };
            offset = Some(match offset {
                Some(before) => self.js.binary(before, BinaryOperator::Addition, step),
                None => step,
            });
        }
        let laid = self.js.bigint(&laid.to_string());
        Some(match offset {
            Some(handed) => self.js.binary(handed, BinaryOperator::Addition, laid),
            None => laid,
        })
    }

    /// The size and the alignment of elements a part is measured from, aligned at `align` where
    /// rustc lays them out.
    pub(crate) fn element_layout(
        &self,
        within: Within,
        align: Option<u64>,
    ) -> Option<[JsExpression<'a>; 2]> {
        let size = self.within_size(within)?;
        let align = match within {
            Within::Laid(_) => self.js.bigint(&align?.to_string()),
            Within::Handed(span) => {
                let handed = self.body.get()?.handed_within(span)?;
                let root = self
                    .site_layouts(Some(handed.site), span)
                    .into_iter()
                    .next()?;
                self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "handedAlign"),
                    [root],
                )
            }
        };
        Some([size, align])
    }

    /// The bytes what the place is a part of spans, a `bigint`.
    pub(crate) fn within_size(&self, within: Within) -> Option<JsExpression<'a>> {
        let span = match within {
            Within::Laid(laid) => return Some(self.js.bigint(&laid.size.to_string())),
            Within::Handed(span) => span,
        };
        let handed = self.body.get()?.handed_within(span)?;
        let root = self
            .site_layouts(Some(handed.site), span)
            .into_iter()
            .next()?;
        Some(
            self.js
                .call(self.runtime_member(RuntimeValue::Ptr, "handedSize"), [root]),
        )
    }

    /// How what the standard call or the index at `span` gives references to lies: as rustc lays it
    /// out, or, of a generic type, as the layouts the item is handed measure it.
    pub(crate) fn layout_at(&self, span: SpanId) -> Option<ElementLayout<JsExpression<'a>>> {
        let body = self.body.get()?;
        if let Some(layout) = body.element_layout(span) {
            return layout.measured(|bytes| Some(self.js.bigint(&bytes.to_string())));
        }
        self.handed_elements(body.handed_layout(span)?, span)
    }

    /// `value`, the operand of type `actual` the call at `span` hands at `position` as `declared`:
    /// a slice handed as a reference to a type parameter whose addresses are read, as the `Ref`
    /// of where its elements start, and one in a box that is a cell of any sized value, laid out.
    pub(crate) fn laid_operand(
        &self,
        value: JsExpression<'a>,
        (declared, actual): (&Type, &Type),
        (span, position): (SpanId, usize),
    ) -> JsExpression<'a> {
        if self.boxes_slice(declared, actual) {
            let laid = self
                .body
                .get()
                .and_then(|body| body.operand_row(span, position))
                .and_then(|laid| self.laid_elements(laid, span));
            return match laid {
                Some(ElementLayout::Row { size, align }) => self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "laidBox"),
                    [value, size, align],
                ),
                Some(
                    ElementLayout::Entries { .. }
                    | ElementLayout::Nodes { .. }
                    | ElementLayout::Payloads { .. },
                )
                | None => value,
            };
        }
        let (
            Type::Reference {
                pointee: parameter, ..
            },
            Type::Reference { pointee, .. },
        ) = (declared, actual)
        else {
            return value;
        };
        if !matches!(**pointee, Type::Slice(_))
            || !generic_pointee(parameter)
            || !self.addressed.own().holds(parameter)
        {
            return value;
        }
        let laid = self
            .body
            .get()
            .and_then(|body| body.operand_row(span, position));
        let layout = laid.and_then(|laid| self.laid_elements(laid, span));
        let Some(ElementLayout::Row { size, align }) = layout else {
            return value;
        };
        // A range of a slice is a view of where it lies once its addresses are read.
        if !self.addressed.own().holds(pointee) {
            self.unplaced(pointee, span);
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "placedSlice"),
            [value, size, align],
        )
    }

    /// How `elements` lie, measured by rustc or by what the item is handed.
    pub(crate) fn laid_elements(
        &self,
        elements: &LaidElements,
        span: SpanId,
    ) -> Option<ElementLayout<JsExpression<'a>>> {
        match elements {
            LaidElements::Known(layout) => {
                layout.measured(|bytes| Some(self.js.bigint(&bytes.to_string())))
            }
            LaidElements::Handed(handed) => self.handed_elements(handed, span),
        }
    }

    /// How elements lie by what the item is handed.
    fn handed_elements(
        &self,
        handed: &HandedLayout,
        span: SpanId,
    ) -> Option<ElementLayout<JsExpression<'a>>> {
        let pointers = |member: &str| self.runtime_member(RuntimeValue::Ptr, member);
        let layout_of = |layout: usize| {
            self.site_layouts(Some(handed.site), span)
                .into_iter()
                .nth(layout)
        };
        handed.elements.measured(|bytes| {
            Some(match bytes {
                HandedBytes::Size { layout } => {
                    self.js.call(pointers("handedSize"), [layout_of(layout)?])
                }
                HandedBytes::Align { layout } => {
                    self.js.call(pointers("handedAlign"), [layout_of(layout)?])
                }
                HandedBytes::Field {
                    layout,
                    variant,
                    field,
                } => self.js.call(
                    pointers("handedField"),
                    [
                        layout_of(layout)?,
                        self.js.number(f64::from(u32::try_from(variant).ok()?)),
                        self.js.number(f64::from(u32::try_from(field).ok()?)),
                    ],
                ),
            })
        })
    }
}
