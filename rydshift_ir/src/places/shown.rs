//! Values of the standard library's that hold text nothing reads the place of: one `Cow::into_owned`
//! owns at once, and a temporary only formatted, under placeholders other than `{:p}`, whose
//! standard `Debug` and `Display` read what the text says and never where it lies.

use crate::body::Body;
use crate::call::CallItem;
use crate::expression::{Expression, ExpressionKind};
use crate::std_item::fmt::{FmtFunction, FmtTrait};
use crate::std_item::item::StdItem;
use crate::std_item::library::LibraryFunction;
use crate::symbol::{LocalId, SpanId};
use crate::walk_ref::visit_expression;

use super::formatted::{bound_element, tuple_element};
use super::roots::{scoped_value, uncopied};

/// The spans of the calls whose value is owned at once or only formatted, as `shown.rs` says.
pub fn shown_values(body: &Body) -> Vec<SpanId> {
    let mut spans = Vec::new();
    let mut pointed: Vec<(LocalId, usize)> = Vec::new();
    let mut formatted: Vec<(LocalId, usize)> = Vec::new();
    visit_expression(&body.value, &mut |expression| {
        let ExpressionKind::Call { call, arguments } = &expression.kind else {
            return;
        };
        match (&call.item, arguments.as_slice()) {
            (CallItem::Std(StdItem::Library(LibraryFunction::CowIntoOwned)), [owned]) => {
                if let Some(made) = called(owned) {
                    spans.push(made.span);
                }
            }
            (CallItem::Std(StdItem::Fmt(FmtFunction::ArgumentNew(fmt_trait))), [argument]) => {
                if let ExpressionKind::Borrow { place, .. } = &uncopied(argument).kind
                    && let ExpressionKind::Deref(inner) = &uncopied(place).kind
                    && let Some(element) = tuple_element(inner)
                {
                    if *fmt_trait == FmtTrait::Pointer {
                        pointed.push(element);
                    } else {
                        formatted.push(element);
                    }
                }
            }
            _ => {}
        }
    });
    for (tuple, index) in formatted {
        if pointed.contains(&(tuple, index)) {
            continue;
        }
        if let Some(element) = bound_element(body, tuple, index)
            && let ExpressionKind::Borrow { place, .. } = &uncopied(element).kind
            && let Some(made) = called(place)
        {
            spans.push(made.span);
        }
    }
    spans
}

/// The call `value` is, under the scopes and copies around it.
fn called(value: &Expression) -> Option<&Expression> {
    let value = scoped_value(uncopied(value));
    matches!(value.kind, ExpressionKind::Call { .. }).then_some(value)
}
