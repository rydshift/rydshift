//! The arguments of a call of a function that takes some `&mut` `inout`: each such argument is the
//! place the borrow names, which Swift's access to it reaches through the call.

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::references::without_copy;
use crate::swift::{Expression as SwiftExpression, Statement};

/// Whether `expression`, a `&mut` handed `inout`, names a place that reading has no effect on, so
/// it is named where the call is made, after the arguments before it: a local, a field of one, or
/// what a local reference refers to.
fn settled_place(expression: &Expression) -> bool {
    if let ExpressionKind::Borrow {
        mutable: true,
        place,
    } = &expression.kind
    {
        return settled_root(without_copy(place));
    }
    matches!(expression.kind, ExpressionKind::Local(_))
}

fn settled_root(place: &Expression) -> bool {
    if let ExpressionKind::Local(_) = place.kind {
        return true;
    }
    if let ExpressionKind::Field { base, .. } | ExpressionKind::TupleField { base, .. } =
        &place.kind
    {
        return settled_root(base);
    }
    if let ExpressionKind::Deref(inner) = &place.kind {
        return matches!(inner.kind, ExpressionKind::Local(_))
            && matches!(inner.ty, Type::Reference { mutable: true, .. });
    }
    false
}

impl<'ir> Lowering<'ir, '_> {
    /// The values of `arguments` of a call of a function that takes its parameter at each
    /// position `passed` names `inout`: the place a settled one names, and for any other the
    /// place its reference reaches, held where the argument is evaluated, so every argument is
    /// evaluated in Rust's order.
    pub(crate) fn passed_arguments(
        &mut self,
        passed: &[bool],
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let named: Vec<bool> = arguments
            .iter()
            .zip(passed)
            .map(|(argument, passed)| *passed && settled_place(argument))
            .collect();
        let evaluated = self.operands(
            arguments
                .iter()
                .zip(&named)
                .filter(|(_, named)| !**named)
                .map(|(argument, _)| argument),
            out,
        )?;
        let mut evaluated = evaluated.into_iter();
        let mut values = Vec::with_capacity(arguments.len());
        for (argument, (passed, named)) in arguments.iter().zip(passed.iter().zip(&named)) {
            if *named {
                let place = self.named_place(argument, span, out)?;
                values.push(SwiftExpression::InOut(Box::new(place)));
                continue;
            }
            let Some(value) = evaluated.next() else {
                self.module
                    .error(span, "rydshift: a call with fewer values than arguments");
                return None;
            };
            if *passed {
                let held = self.spill(value, out);
                values.push(SwiftExpression::InOut(Box::new(held.member("value"))));
            } else {
                values.push(value);
            }
        }
        Some(values)
    }

    /// The Swift place a settled `&mut` argument names.
    fn named_place(
        &mut self,
        argument: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ExpressionKind::Borrow { place, .. } = &argument.kind else {
            // A local reference handed on: the place it reaches.
            return Some(self.value(argument, out)?.member("value"));
        };
        let place = without_copy(place);
        if let ExpressionKind::Deref(inner) = &place.kind {
            return self.dereferenced_place(inner, span, out);
        }
        self.place(place, out)
    }
}
