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

/// The call `value` is, under the scopes, copies and temporaries around it.
fn called(value: &Expression) -> Option<&Expression> {
    let mut value = scoped_value(uncopied(value));
    while let ExpressionKind::Temporary { value: held, .. } = &value.kind {
        value = scoped_value(uncopied(held));
    }
    matches!(value.kind, ExpressionKind::Call { .. }).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::shown_values;
    use crate::body::{Block, Body, Statement};
    use crate::call::Call;
    use crate::expression::{Expression, ExpressionKind, TemporaryScope};
    use crate::pattern::{BindingRead, Pattern};
    use crate::std_item::fmt::{FmtFunction, FmtTrait};
    use crate::std_item::item::StdItem;
    use crate::std_item::library::LibraryFunction;
    use crate::symbol::{CrateKey, LocalId, SpanId};
    use crate::types::Type;

    fn span(index: usize) -> SpanId {
        SpanId {
            krate: CrateKey(0),
            index,
        }
    }

    fn at(kind: ExpressionKind, index: usize) -> Expression {
        Expression {
            kind,
            ty: Type::Unit,
            span: span(index),
        }
    }

    fn borrow(place: Expression) -> Expression {
        at(
            ExpressionKind::Borrow {
                mutable: false,
                place: Box::new(place),
            },
            0,
        )
    }

    fn called(item: StdItem, argument: Expression, index: usize) -> Expression {
        at(
            ExpressionKind::Call {
                call: Call::std(item),
                arguments: vec![argument],
            },
            index,
        )
    }

    /// `format_args!("{:?}", made)` as rustc binds its arguments: a tuple of borrows of them,
    /// held in a temporary where `temporary` says, and an argument made of each element.
    fn formatted(made: Expression, temporary: bool) -> Body {
        let tuple = LocalId(0);
        let element = if temporary {
            at(
                ExpressionKind::Temporary {
                    value: Box::new(made),
                    scope: TemporaryScope::Block,
                    local: LocalId(1),
                },
                0,
            )
        } else {
            made
        };
        let read = at(
            ExpressionKind::TupleField {
                base: Box::new(at(ExpressionKind::Local(tuple), 0)),
                index: 0,
            },
            0,
        );
        let argument = called(
            StdItem::Fmt(FmtFunction::ArgumentNew(FmtTrait::Debug)),
            borrow(at(ExpressionKind::Deref(Box::new(read)), 0)),
            0,
        );
        let mut body = Body::empty(span(0));
        body.value = at(
            ExpressionKind::Block(Block {
                statements: vec![Statement::Let {
                    pattern: Pattern::Binding {
                        local: tuple,
                        read: BindingRead::Move,
                    },
                    initializer: Some(Box::new(at(
                        ExpressionKind::Tuple(vec![borrow(element)]),
                        0,
                    ))),
                    otherwise: None,
                }],
                tail: Some(Box::new(argument)),
            }),
            0,
        );
        body
    }

    /// `String::from_utf8_lossy(bytes)`, made at span 7.
    fn lossy() -> Expression {
        called(
            StdItem::Library(LibraryFunction::StringFromUtf8Lossy),
            at(ExpressionKind::Local(LocalId(2)), 0),
            7,
        )
    }

    #[test]
    fn a_call_only_formatted_is_shown_whether_or_not_it_is_a_temporary() {
        assert_eq!(shown_values(&formatted(lossy(), false)), vec![span(7)]);
        assert_eq!(shown_values(&formatted(lossy(), true)), vec![span(7)]);
    }
}
