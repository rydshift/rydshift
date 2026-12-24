//! The reference a `{:p}` placeholder writes the address of, as `format_args!` hands it: each
//! argument borrowed into a tuple it binds, and the placeholder's argument a reborrow of what an
//! element of that tuple refers to.

use crate::body::{Body, Statement};
use crate::call::CallItem;
use crate::expression::{Expression, ExpressionKind};
use crate::pattern::Pattern;
use crate::std_item::fmt::FmtFunction;
use crate::std_item::item::StdItem;
use crate::symbol::{LocalId, SpanId};
use crate::types::Type;
use crate::walk_ref::visit_expression;

use super::guards::dereferenced_guard;
use super::ranged::ranged_row;
use super::roots::{PlaceRoot, place_root, scoped_value, uncopied};

/// The reference whose referent `argument`, the `&T` a formatting argument is made of, borrows:
/// `r` of `&r`, and of `&*args.N` the reference the tuple `args` was given at `N` as `&r`.
pub fn formatted_reference<'ir>(
    body: &'ir Body,
    argument: &'ir Expression,
) -> Option<&'ir Expression> {
    let ExpressionKind::Borrow { place, .. } = &uncopied(argument).kind else {
        return None;
    };
    let place = uncopied(place);
    let ExpressionKind::Deref(inner) = &place.kind else {
        return Some(place);
    };
    let borrowed = match &uncopied(inner).kind {
        ExpressionKind::TupleField { .. } => {
            let (tuple, index) = tuple_element(inner)?;
            uncopied(bound_element(body, tuple, index)?)
        }
        _ => uncopied(inner),
    };
    match &borrowed.kind {
        ExpressionKind::Borrow { place, .. } => Some(uncopied(place)),
        _ => None,
    }
}

/// The spans of the elements of each tuple `format_args!` borrows its arguments into, whose
/// places nothing reads: a placeholder reads each element's value, and `{:p}` the reference it
/// was made of (`formatted_reference`).
pub fn formatted_elements(body: &Body) -> Vec<SpanId> {
    let mut tuples = Vec::new();
    visit_expression(&body.value, &mut |expression| {
        if let ExpressionKind::Call { call, arguments } = &expression.kind
            && matches!(
                call.item,
                CallItem::Std(StdItem::Fmt(FmtFunction::ArgumentNew(_)))
            )
            && let [argument] = arguments.as_slice()
            && let ExpressionKind::Borrow { place, .. } = &uncopied(argument).kind
            && let ExpressionKind::Deref(inner) = &uncopied(place).kind
            && let Some((tuple, _)) = tuple_element(inner)
            && !tuples.contains(&tuple)
        {
            tuples.push(tuple);
        }
    });
    let mut spans = Vec::new();
    for tuple in tuples {
        let mut index = 0;
        while let Some(element) = bound_element(body, tuple, index) {
            spans.push(element.span);
            // `&*r`, as an index a program's `Index` gives is borrowed, is `r`.
            let mut element_of = uncopied(element);
            while let Some(made_of) = made_of(element_of) {
                element_of = made_of;
                spans.push(element_of.span);
            }
            // `&r` of a reference `r` hands the placeholder `r`, which it reads through.
            if let ExpressionKind::Borrow { place, .. } = &uncopied(element).kind
                && matches!(place.ty, Type::Reference { .. })
            {
                let mut reference = uncopied(place);
                spans.push(reference.span);
                // And `&*r` is `r`, and a range of a row is made of the row's reference, whose own
                // places are no more read.
                while let Some(made_of) = made_of(reference) {
                    reference = made_of;
                    spans.push(reference.span);
                }
            }
            index = index.saturating_add(1);
        }
    }
    spans
}

/// The reference `reference` is a reborrow of, or a range of the row of.
fn made_of(reference: &Expression) -> Option<&Expression> {
    if let ExpressionKind::Borrow { place, .. } = &reference.kind {
        return match &uncopied(place).kind {
            ExpressionKind::Deref(referent) => Some(uncopied(referent)),
            _ => None,
        };
    }
    ranged_row(reference).map(uncopied)
}

/// The local tuple and the position `args.N` reads.
pub(super) fn tuple_element(expression: &Expression) -> Option<(LocalId, usize)> {
    let ExpressionKind::TupleField { base, index } = &uncopied(expression).kind else {
        return None;
    };
    match &uncopied(base).kind {
        ExpressionKind::Local(tuple) => Some((*tuple, *index)),
        _ => None,
    }
}

/// The element at `index` of the tuple `local` is bound to by a `let` of the body.
pub(super) fn bound_element(body: &Body, local: LocalId, index: usize) -> Option<&Expression> {
    let mut found = None;
    visit_expression(&body.value, &mut |expression| {
        let ExpressionKind::Block(block) = &expression.kind else {
            return;
        };
        for statement in &block.statements {
            if let Statement::Let {
                pattern: Pattern::Binding { local: bound, .. },
                initializer: Some(initializer),
                otherwise: None,
            } = statement
                && *bound == local
                && let ExpressionKind::Tuple(elements) = &scoped_value(initializer).kind
            {
                found = elements.get(index);
            }
        }
    });
    found
}

/// Whether `reference` borrows what a guard lends, or a part of it, whose place the guard says once
/// it is asked: the tuple `format_args!` binds holds it where it lies.
pub fn formatted_guard(reference: &Expression) -> bool {
    let ExpressionKind::Borrow { place, .. } = &uncopied(reference).kind else {
        return false;
    };
    let Some((PlaceRoot::Referred(inner), _)) = place_root(place) else {
        return false;
    };
    matches!(
        &uncopied(inner).kind,
        ExpressionKind::Call { call, arguments } if dereferenced_guard(call, arguments).is_some()
    )
}

/// Whether the reference `reference` reads only places, so making it again where it is formatted
/// runs nothing twice: a local, or a borrow of such a place.
pub fn read_again(reference: &Expression) -> bool {
    match &uncopied(reference).kind {
        ExpressionKind::Local(_) => true,
        ExpressionKind::Borrow { place, .. } => only_places(place),
        _ => false,
    }
}

/// Whether reading `place` reads only places: a local, its fields, its elements at a local or a
/// literal index, and what a local or a borrow of such a place refers to.
pub fn only_places(place: &Expression) -> bool {
    match &uncopied(place).kind {
        ExpressionKind::Local(_) => true,
        ExpressionKind::Field { base, .. } | ExpressionKind::TupleField { base, .. } => {
            only_places(base)
        }
        // The borrow `format_args!` holds keeps a slice's length as it is, so its element at
        // the same index is the one the first read found in bounds.
        ExpressionKind::Index { base, index, .. } => {
            matches!(base.ty, Type::Array { .. } | Type::Slice(_))
                && only_places(base)
                && matches!(
                    uncopied(index).kind,
                    ExpressionKind::Local(_) | ExpressionKind::Literal(_)
                )
        }
        ExpressionKind::Deref(inner) => read_again(inner),
        _ => false,
    }
}
