//! How the elements of a collection are measured: by the size, the alignment and the fields of the
//! types that hold them, which rustc lays out where they are known and the item is handed the
//! layouts of where they are generic.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_middle::ty::layout::LayoutCx;
use rustc_middle::ty::{Ty, TyKind, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::body::{ElementLayout, HandedBytes, HandedLayout, LaidElements};

use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;

/// The layout of a collection's elements, each measure one of those of `layouts`.
pub(super) struct Measured<'tcx> {
    pub(super) layouts: Vec<Ty<'tcx>>,
    pub(super) elements: ElementLayout<HandedBytes>,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Records `measured` for the expression at `span` being resolved.
    pub(super) fn record_measured(&mut self, measured: Measured<'tcx>, span: Span) {
        match self.laid_elements(measured, span) {
            Some(LaidElements::Known(layout)) => self.pending.layouts.push(layout),
            Some(LaidElements::Handed(layout)) => self.pending.handed.push(layout),
            None => {}
        }
    }

    /// `measured` at `span`, laid out by rustc or by what the item is handed, which it is only
    /// where the crate makes addresses.
    pub(super) fn laid_elements(
        &self,
        measured: Measured<'tcx>,
        span: Span,
    ) -> Option<LaidElements> {
        let Measured { layouts, elements } = measured;
        if layouts.iter().any(|layout| layout.has_param()) {
            return self.resolver.makes_addresses().then(|| {
                let site =
                    self.resolver
                        .layout_site(self.owner, span, DemandKind::Standard(layouts));
                LaidElements::Handed(HandedLayout { site, elements })
            });
        }
        let cx = LayoutCx::new(self.resolver.tcx, self.typing_env);
        let known = elements.measured(|bytes| match bytes {
            HandedBytes::Size { layout } => {
                Some(self.laid_out(*layouts.get(layout)?)?.size.bytes())
            }
            HandedBytes::Align { layout } => {
                Some(self.laid_out(*layouts.get(layout)?)?.align.abi.bytes())
            }
            HandedBytes::Field {
                layout,
                variant,
                field,
            } => Some(
                self.laid_out(*layouts.get(layout)?)?
                    .for_variant(&cx, VariantIdx::from_usize(variant))
                    .fields
                    .offset(field)
                    .bytes(),
            ),
        });
        known.map(LaidElements::Known)
    }
}

/// The elements of a slice, an array, a vector, a deque or a heap, in a row.
pub(super) fn row_layout(receiver: Ty<'_>) -> Option<Measured<'_>> {
    let element = match receiver.kind() {
        TyKind::Slice(element) | TyKind::Array(element, _) => *element,
        TyKind::Adt(_, arguments) => arguments.types().next()?,
        _ => return None,
    };
    Some(Measured {
        layouts: vec![element],
        elements: ElementLayout::Row {
            size: HandedBytes::Size { layout: 0 },
            align: HandedBytes::Align { layout: 0 },
        },
    })
}

/// The field `name` of the struct `holder`, the first of the layouts measured.
pub(super) fn struct_field(holder: Ty<'_>, name: &str) -> Option<HandedBytes> {
    let TyKind::Adt(adt, _) = holder.kind() else {
        return None;
    };
    let field =
        adt.non_enum_variant().fields.iter_enumerated().find_map(
            |(index, field): (FieldIdx, _)| (field.name.as_str() == name).then_some(index),
        )?;
    Some(HandedBytes::Field {
        layout: 0,
        variant: 0,
        field: field.index(),
    })
}
