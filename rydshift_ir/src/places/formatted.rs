//! The reference a `{:p}` placeholder writes the address of, as `format_args!` hands it: each
//! argument borrowed into a tuple it binds, and the placeholder's argument a reborrow of what an
//! element of that tuple refers to.

use crate::body::{Body, Statement};
use crate::expression::{Expression, ExpressionKind};
use crate::pattern::Pattern;
use crate::symbol::LocalId;
use crate::types::Type;
use crate::walk_ref::visit_expression;

use super::roots::{scoped_value, uncopied};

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
        ExpressionKind::TupleField { base, index } => match &uncopied(base).kind {
            ExpressionKind::Local(tuple) => uncopied(bound_element(body, *tuple, *index)?),
            _ => return None,
        },
        _ => uncopied(inner),
    };
    match &borrowed.kind {
        ExpressionKind::Borrow { place, .. } => Some(uncopied(place)),
        _ => None,
    }
}

/// The element at `index` of the tuple `local` is bound to by a `let` of the body.
fn bound_element(body: &Body, local: LocalId, index: usize) -> Option<&Expression> {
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
fn only_places(place: &Expression) -> bool {
    match &uncopied(place).kind {
        ExpressionKind::Local(_) => true,
        ExpressionKind::Field { base, .. } | ExpressionKind::TupleField { base, .. } => {
            only_places(base)
        }
        ExpressionKind::Index { base, index, .. } => {
            matches!(base.ty, Type::Array { .. })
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
