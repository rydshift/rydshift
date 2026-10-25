//! What each layout query of the crate is asked of: the type, where it is named, and the
//! layout the type has in this session. An island is compiled for a target of its own, where
//! a type may be laid out differently; a query there would then answer differently than the
//! program the crate was analysed as, so the two sessions compare what they find.

use rustc_abi::{FieldsShape, Variants};
use rustc_hir::def_id::LocalDefId;
use rustc_middle::thir::visit::{Visitor, walk_expr};
use rustc_middle::thir::{Expr, Thir};
use rustc_middle::ty::layout::{LayoutCx, TyAndLayout};
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_middle::ty::{Ty, TyCtxt, TyKind, TypeVisitableExt, TypingEnv, Unnormalized};
use rustc_span::Span;
use rydshift_ir::island::manifest::LayoutFact;
use rydshift_ir::need::LayoutAspect;

use super::home::file_of;
use crate::resolve::paths::std_key;

/// Where the fields of `layout` are, in bytes from its start.
fn offsets(layout: &TyAndLayout<'_>) -> String {
    match &layout.fields {
        FieldsShape::Primitive => "nowhere".to_owned(),
        // An array may have more elements than can be listed, each one stride from the last.
        FieldsShape::Array { stride, .. } => format!("every {}", stride.bytes()),
        FieldsShape::Union(_) | FieldsShape::Arbitrary { .. } => (0..layout.fields.count())
            .map(|index| layout.fields.offset(index).bytes().to_string())
            .collect::<Vec<String>>()
            .join(", "),
    }
}

/// What a query that learns `aspect` learns of `layout`, as a phrase that finishes "the type
/// is".
fn answer<'tcx>(cx: &LayoutCx<'tcx>, layout: TyAndLayout<'tcx>, aspect: LayoutAspect) -> String {
    // A slice has no size of its own: what is asked of one is the size of its elements.
    let size = match &layout.fields {
        FieldsShape::Array { stride, .. } if layout.is_unsized() => {
            format!("{} bytes an element", stride.bytes())
        }
        _ => format!("{} bytes", layout.size.bytes()),
    };
    let alignment = format!("aligned to {}", layout.align.abi.bytes());
    match aspect {
        LayoutAspect::Size => size,
        LayoutAspect::Alignment => alignment,
        LayoutAspect::SizeAndAlignment => format!("{size} {alignment}"),
        LayoutAspect::Fields => {
            let mut places = vec![offsets(&layout)];
            if let Variants::Multiple { variants, .. } = &layout.variants {
                places.extend(
                    variants
                        .indices()
                        .map(|index| offsets(&layout.for_variant(cx, index))),
                );
            }
            format!("laid out with its fields at {}", places.join("; "))
        }
    }
}

struct QueryScan<'scan, 'tcx> {
    tcx: TyCtxt<'tcx>,
    thir: &'scan Thir<'tcx>,
    /// Each type a layout query is asked of, what the query learns, and where it is named.
    asked: &'scan mut Vec<(Ty<'tcx>, LayoutAspect, Span)>,
}

impl<'scan, 'tcx> Visitor<'scan, 'tcx> for QueryScan<'scan, 'tcx> {
    fn thir(&self) -> &'scan Thir<'tcx> {
        self.thir
    }

    fn visit_expr(&mut self, expr: &'scan Expr<'tcx>) {
        // A query is a function of the standard library, called or only named, and what it
        // is asked of is a type argument of it.
        if let TyKind::FnDef(function, arguments) = expr.ty.kind()
            && !function.is_local()
            && let Some(aspect) = LayoutAspect::of_std_function(&std_key(self.tcx, *function))
        {
            self.asked.extend(
                arguments
                    .skip_binder()
                    .types()
                    .map(|ty| (ty, aspect, expr.span)),
            );
        }
        walk_expr(self, expr);
    }
}

/// The layout of every type a body of the crate asks the layout of, and where it asks. A
/// type that is not known until the function around it is given its own types has none here.
pub(crate) fn layout_facts(tcx: TyCtxt<'_>) -> Vec<(LayoutFact, Span)> {
    let mut asked = Vec::new();
    for owner in tcx.hir_body_owners() {
        scan_body(tcx, owner, &mut asked);
    }
    let typing_env = TypingEnv::fully_monomorphized();
    let cx = LayoutCx::new(tcx, typing_env);
    let source_map = tcx.sess.source_map();
    let mut facts: Vec<(LayoutFact, Span)> = Vec::new();
    for (ty, aspect, span) in asked {
        if ty.has_non_region_param() {
            continue;
        }
        let Ok(ty) = tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(ty))
        else {
            continue;
        };
        let Ok(layout) = tcx.layout_of(typing_env.as_query_input(ty)) else {
            continue;
        };
        let Some(file) = file_of(tcx, span) else {
            continue;
        };
        let place = source_map.lookup_char_pos(span.lo());
        let fact = LayoutFact {
            file,
            line: place.line,
            column: place.col.0,
            ty: with_no_trimmed_paths!(ty.to_string()),
            answer: answer(&cx, layout, aspect),
        };
        if !facts.iter().any(|(known, _)| *known == fact) {
            facts.push((fact, span));
        }
    }
    facts
}

fn scan_body<'tcx>(
    tcx: TyCtxt<'tcx>,
    owner: LocalDefId,
    asked: &mut Vec<(Ty<'tcx>, LayoutAspect, Span)>,
) {
    let Ok((thir, root)) = tcx.thir_body(owner) else {
        return;
    };
    let thir = thir.borrow();
    QueryScan {
        tcx,
        thir: &thir,
        asked,
    }
    .visit_expr(&thir[root]);
}
