//! Where a place lies in what it is a part of: as rustc laid it out, or, where their types are
//! generic, by the layouts the item is handed (`rydshift_ir::coercion::HandedWithin`), which the
//! runtime reads the offsets of fields and the sizes of elements out of.

use rydshift_ir::body::{BoundWithin, ElementLayout, HandedBytes, HandedLayout, LaidElements};
use rydshift_ir::coercion::{HandedPart, PlaceWithin};
use rydshift_ir::symbol::SpanId;

use super::Lowering;
use super::addressed_references::placed::element_row;
use super::operators::infix;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Type as SwiftType};

/// Where a place lies in what it is a part of.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Within {
    Laid(PlaceWithin),
    /// By the layouts handed for the borrow at this span.
    Handed(SpanId),
}

/// The literal `value`.
pub(crate) fn unsigned(value: u64) -> SwiftExpression {
    SwiftExpression::Literal(Literal::Integer {
        magnitude: u128::from(value),
        negative: false,
    })
}

impl From<BoundWithin> for Within {
    fn from(within: BoundWithin) -> Self {
        match within {
            BoundWithin::Laid(laid) => Self::Laid(laid),
            BoundWithin::Handed(span) => Self::Handed(span),
        }
    }
}

impl Lowering<'_, '_> {
    /// How what the standard call or the index at `span` gives references to lies: as rustc lays it
    /// out, or, of a generic type, as the layouts the item is handed measure it.
    pub(crate) fn layout_at(&self, span: SpanId) -> Option<ElementLayout<SwiftExpression>> {
        if let Some(layout) = self.body.element_layout(span) {
            return layout.measured(|bytes| Some(unsigned(bytes)));
        }
        self.handed_elements(self.body.handed_layout(span)?, span)
    }

    /// `value`, the slice the call at `span` hands at `position` as a reference to a type
    /// parameter, laid out as the driver gives, which its address in generic code is read by.
    pub(crate) fn laid_operand(
        &self,
        value: SwiftExpression,
        span: SpanId,
        position: usize,
    ) -> SwiftExpression {
        let layout = match self.body.operand_row(span, position) {
            Some(LaidElements::Known(layout)) => layout.measured(|bytes| Some(unsigned(bytes))),
            Some(LaidElements::Handed(handed)) => self.handed_elements(handed, span),
            None => None,
        };
        match layout.and_then(element_row) {
            Some(row) => value.member("laidOut").call(vec![row]),
            None => value,
        }
    }

    /// The row of `borrowed`, the slice a `Cow` nested in the operand at `position` of the call at
    /// `span` borrows, which generic code holding the `Cow` as a type parameter's value places it
    /// by (`Body::nested_row`).
    pub(crate) fn nested_operand_row(
        &self,
        (span, position): (SpanId, usize),
        borrowed: &rydshift_ir::types::Type,
    ) -> Option<SwiftExpression> {
        let layout = match self.body.nested_row(span, position, borrowed)? {
            LaidElements::Known(layout) => layout.measured(|bytes| Some(unsigned(bytes))),
            LaidElements::Handed(handed) => self.handed_elements(handed, span),
        };
        layout.and_then(element_row)
    }

    /// The same, as the `MutRef` generic code takes.
    pub(crate) fn lent_operand(
        &self,
        value: SwiftExpression,
        span: SpanId,
        position: usize,
    ) -> SwiftExpression {
        self.laid_operand(value, span, position).member("lent")
    }

    /// How elements lie by what the item is handed.
    fn handed_elements(
        &self,
        handed: &HandedLayout,
        span: SpanId,
    ) -> Option<ElementLayout<SwiftExpression>> {
        let kinds = self
            .module
            .site_layouts(handed.site, span)?
            .iter()
            .map(|layout| {
                self.module
                    .layout_kind(layout, span)
                    .map(SwiftExpression::Metatype)
            })
            .collect::<Option<Vec<_>>>()?;
        let pointers = || Runtime::RawPointers.value();
        let measure = |member: &str, layout: usize| {
            let laid = pointers()
                .member("handedLayout")
                .call(vec![kinds.get(layout)?.clone()]);
            Some(
                SwiftExpression::TypeName(SwiftType::named("Swift", &["UInt"]))
                    .call(vec![laid.member(member)]),
            )
        };
        handed.elements.measured(|bytes| match bytes {
            HandedBytes::Size { layout } => measure("size", layout),
            HandedBytes::Align { layout } => measure("align", layout),
            HandedBytes::Field {
                layout,
                variant,
                field,
            } => Some(pointers().member("handedField").call(vec![
                kinds.get(layout)?.clone(),
                unsigned(u64::try_from(variant).ok()?),
                unsigned(u64::try_from(field).ok()?),
            ])),
        })
    }

    /// Where the place the borrow at `span` borrows lies within what it is a part of.
    pub(crate) fn place_within(&self, span: SpanId) -> Option<Within> {
        self.body
            .borrow_within(span)
            .map(Within::Laid)
            .or_else(|| self.body.handed_within(span).map(|_| Within::Handed(span)))
    }

    /// `within`, laid out by rustc, or else where the borrow at `span` lies by what is handed.
    pub(crate) fn laid_or_handed(
        &self,
        within: Option<PlaceWithin>,
        span: SpanId,
    ) -> Option<Within> {
        within.map(Within::Laid).or_else(|| self.place_within(span))
    }

    /// The layouts the borrow at `span` is handed, each as its metatype.
    fn handed_kinds(&self, span: SpanId) -> Option<(Vec<SwiftExpression>, &[HandedPart])> {
        let handed = self.body.handed_within(span)?;
        let mut kinds = Vec::new();
        for layout in self.module.site_layouts(handed.site, span)? {
            kinds.push(SwiftExpression::Metatype(
                self.module.layout_kind(layout, span)?,
            ));
        }
        Some((kinds, &handed.parts))
    }

    /// The bytes into what it is a part of the place lies, a `Swift.UInt`.
    pub(crate) fn within_offset(&self, within: Within) -> Option<SwiftExpression> {
        let span = match within {
            Within::Laid(laid) => return Some(unsigned(laid.offset)),
            Within::Handed(span) => span,
        };
        let (kinds, parts) = self.handed_kinds(span)?;
        let pointers = || Runtime::RawPointers.value();
        let mut laid = 0u64;
        let mut offset: Option<SwiftExpression> = None;
        for part in parts {
            let step = match *part {
                HandedPart::Laid(bytes) => {
                    laid = laid.checked_add(bytes)?;
                    continue;
                }
                HandedPart::Field {
                    layout,
                    variant,
                    field,
                } => pointers().member("handedField").call(vec![
                    kinds.get(layout)?.clone(),
                    unsigned(u64::try_from(variant).ok()?),
                    unsigned(u64::try_from(field).ok()?),
                ]),
                HandedPart::Element { layout, index } => pointers()
                    .member("handedElement")
                    .call(vec![kinds.get(layout)?.clone(), unsigned(index)]),
            };
            offset = Some(match offset {
                Some(before) => infix("+", before, step),
                None => step,
            });
        }
        Some(match offset {
            Some(handed) if laid == 0 => handed,
            Some(handed) => infix("+", handed, unsigned(laid)),
            None => unsigned(laid),
        })
    }

    /// The `ElementRow` of elements `part` is measured from, aligned at `align` where rustc lays
    /// them out.
    pub(crate) fn element_row(
        &self,
        within: Within,
        align: Option<u64>,
    ) -> Option<SwiftExpression> {
        let row = Runtime::ElementRow.value();
        match within {
            Within::Laid(laid) => Some(row.call(vec![unsigned(laid.size), unsigned(align?)])),
            Within::Handed(span) => {
                let (kinds, _) = self.handed_kinds(span)?;
                Some(row.call(vec![
                    Runtime::RawPointers
                        .value()
                        .member("handedLayout")
                        .call(vec![kinds.into_iter().next()?]),
                ]))
            }
        }
    }

    /// The bytes what the place is a part of spans, a `Swift.Int`.
    pub(crate) fn within_size(&self, within: Within) -> Option<SwiftExpression> {
        let span = match within {
            Within::Laid(laid) => return Some(unsigned(laid.size)),
            Within::Handed(span) => span,
        };
        let (kinds, _) = self.handed_kinds(span)?;
        Some(
            Runtime::RawPointers
                .value()
                .member("handedSize")
                .call(vec![kinds.into_iter().next()?]),
        )
    }
}
