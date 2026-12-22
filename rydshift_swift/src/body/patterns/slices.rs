//! Slice patterns: matched against an array, a Swift array, or a slice, an `ArraySlice` where it
//! is borrowed to read and the runtime's `MutSlice` where it is borrowed to change. Both of those
//! are read alike, by position from their `startIndex` and back from their `endIndex`.

use rydshift_ir::pattern::{Pattern, SliceKind, SliceRest, SliceRestView};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Matched, infix};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Type as SwiftType};

/// A slice pattern's parts: those matched from the front, the rest, and those from the back.
pub(crate) struct Sliced<'ir> {
    pub(crate) kind: SliceKind,
    pub(crate) prefix: &'ir [Pattern],
    pub(crate) rest: Option<&'ir SliceRest>,
    pub(crate) suffix: &'ir [Pattern],
}

/// What a slice pattern is matched against.
#[derive(Clone, Copy)]
enum Held {
    /// A Swift array of `length` elements, which its type says.
    Array { length: usize },
    /// An `ArraySlice` or a `MutSlice`, of any length.
    Elements,
}

/// Where an element a slice pattern names is: `index` from the front, or from the back.
#[derive(Clone, Copy)]
enum Position {
    Front(usize),
    Back(usize),
}

/// `base[index]`.
fn subscript(base: SwiftExpression, index: SwiftExpression) -> SwiftExpression {
    SwiftExpression::Subscript {
        base: Box::new(base),
        index: Box::new(index),
    }
}

impl Held {
    /// The element of `place` at `position`.
    fn element(self, place: &SwiftExpression, position: Position) -> SwiftExpression {
        let index = match (self, position) {
            (Held::Array { .. }, Position::Front(index)) => SwiftExpression::index(index),
            (Held::Array { length }, Position::Back(index)) => {
                SwiftExpression::index(length.saturating_sub(index))
            }
            (Held::Elements, Position::Front(index)) => infix(
                "+",
                place.clone().member("startIndex"),
                SwiftExpression::index(index),
            ),
            (Held::Elements, Position::Back(index)) => infix(
                "-",
                place.clone().member("endIndex"),
                SwiftExpression::index(index),
            ),
        };
        subscript(place.clone(), index)
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// What the slice pattern `sliced` asks of `place`, a value of `ty`, and what it binds: a
    /// slice's length is tested, exactly where the pattern has no rest, and each element is read
    /// by its position from the front or the back.
    pub(crate) fn slice_pattern(
        &mut self,
        sliced: Sliced<'ir>,
        place: SwiftExpression,
        ty: &Type,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        let (held, element) = match (sliced.kind, ty) {
            (SliceKind::Array { length }, Type::Array { element, .. }) => {
                (Held::Array { length }, element.as_ref())
            }
            (SliceKind::Slice, Type::Slice(element)) => (Held::Elements, element.as_ref()),
            (SliceKind::Array { .. } | SliceKind::Slice, _) => {
                self.module.error(
                    span,
                    "rydshift: a slice pattern of what is no array or slice of its kind",
                );
                return None;
            }
        };
        let suffix = sliced.suffix.len();
        if let Held::Elements = held {
            matched.condition(infix(
                if sliced.rest.is_some() { ">=" } else { "==" },
                place.clone().member("count"),
                SwiftExpression::index(sliced.prefix.len().saturating_add(suffix)),
            ));
        }
        // What it binds is bound in the order the pattern writes it, which Rust drops in reverse:
        // the front, the rest, then the back.
        for (index, pattern) in sliced.prefix.iter().enumerate() {
            let element_place = held.element(&place, Position::Front(index));
            self.pattern(pattern, element_place, element, span, matched)?;
        }
        if let Some(rest) = sliced.rest {
            let start = SwiftExpression::index(sliced.prefix.len());
            let lent = match (held, &rest.view) {
                // A copy of the elements between, or a borrow of them: an array, which Rust's
                // `&[T; N]` is.
                (Held::Array { length }, SliceRestView::Shared(_)) => {
                    let between = infix(
                        "..<",
                        start,
                        SwiftExpression::index(length.saturating_sub(suffix)),
                    );
                    SwiftExpression::TypeName(SwiftType::named("Swift", &["Array"]))
                        .call(vec![subscript(place.clone(), between)])
                }
                (Held::Array { .. }, SliceRestView::Mutable(_)) => {
                    let array = self.place_reference(place.clone(), ty, span)?;
                    Runtime::MutSlice.value().member("arrayRest").call(vec![
                        array,
                        start,
                        SwiftExpression::index(suffix),
                    ])
                }
                // One held where it lies is rested as a mutable one is.
                (Held::Elements, SliceRestView::Shared(_)) if self.held_part(ty) => place
                    .clone()
                    .member("rest")
                    .call(vec![start, SwiftExpression::index(suffix)]),
                (Held::Elements, SliceRestView::Shared(_)) => {
                    SwiftExpression::TypeName(Runtime::Slices.ty(vec![self.ty(element, span)?]))
                        .member("rest")
                        .call(vec![place.clone(), start, SwiftExpression::index(suffix)])
                }
                (Held::Elements, SliceRestView::Mutable(_)) => place
                    .clone()
                    .member("rest")
                    .call(vec![start, SwiftExpression::index(suffix)]),
            };
            self.rest_binding(rest, lent, matched)?;
        }
        for (index, pattern) in sliced.suffix.iter().enumerate() {
            let element_place = held.element(&place, Position::Back(suffix.saturating_sub(index)));
            self.pattern(pattern, element_place, element, span, matched)?;
        }
        Some(())
    }

    /// Binds what the rest of a slice pattern stands for, `lent`, where it is bound: `name @ ..`
    /// is a binding of the rest with nothing more asked of it.
    fn rest_binding(
        &mut self,
        rest: &'ir SliceRest,
        lent: SwiftExpression,
        matched: &mut Matched,
    ) -> Option<()> {
        match rest.pattern.as_ref() {
            Pattern::Wildcard => Some(()),
            Pattern::Never => {
                matched.condition(SwiftExpression::Literal(Literal::Bool(false)));
                Some(())
            }
            Pattern::Binding { local, .. } => {
                matched.bindings.push((*local, lent));
                Some(())
            }
            Pattern::BindingAt { local, pattern, .. }
                if matches!(pattern.as_ref(), Pattern::Wildcard) =>
            {
                matched.bindings.push((*local, lent));
                Some(())
            }
            Pattern::BindingAt { .. }
            | Pattern::Deref { .. }
            | Pattern::Literal { .. }
            | Pattern::Range { .. }
            | Pattern::Or { .. }
            | Pattern::Tuple(_)
            | Pattern::Slice { .. }
            | Pattern::Adt { .. }
            | Pattern::StdAdt { .. }
            // Rust writes the rest of a slice pattern as `..` or `name @ ..` alone.
            | Pattern::DerefCall { .. } => {
                self.module.error(
                    rest.span,
                    "rydshift: the rest of a slice pattern that is no binding",
                );
                None
            }
        }
    }
}
