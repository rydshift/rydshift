//! `let (head, tail) = slice.split_at(middle);` where the crate reads where the halves lie: each
//! half is the `MutSlice` of the elements it holds, a window of the slice it was split from.

use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::located::handed_location;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::references::without_copy;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// `let pattern = initializer;` where `pattern` binds the halves `split_at` gives of a slice
    /// the crate reads the address of: each is kept as its `MutSlice`. `None` for any other.
    pub(crate) fn placed_split(
        &mut self,
        pattern: &Pattern,
        initializer: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Option<Vec<(LocalId, String)>>> {
        let Pattern::Tuple(fields) = pattern else {
            return None;
        };
        let split = split_call(initializer)?;
        // A half the pattern leaves out, or matches with `_`, binds nothing.
        let mut halves: [Option<LocalId>; 2] = [None, None];
        for (position, field) in fields {
            let half = halves.get_mut(*position)?;
            if let Pattern::Binding {
                local,
                read: BindingRead::Move | BindingRead::Copy { .. },
            } = field
            {
                *half = Some(*local);
            } else if !matches!(field, Pattern::Wildcard) {
                return None;
            }
        }
        let [head, tail] = &halves;
        let placed = |local: &Option<LocalId>| {
            local.and_then(|local| self.body.local(local)).is_some_and(|declared| {
                matches!(&declared.ty, Type::Reference { pointee, .. } if matches!(**pointee, Type::Slice(_)))
                    && self.module.addressed_reference(&declared.ty)
            })
        };
        if !placed(head) && !placed(tail) {
            return None;
        }
        let span = initializer.span;
        Some(self.split_halves(halves, split, span, out))
    }

    /// The halves of `slice` at `middle`, each bound to its local as a window of `slice`'s
    /// `MutSlice`, which panics where the middle is past the end.
    fn split_halves(
        &mut self,
        halves: [Option<LocalId>; 2],
        split: Split<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(LocalId, String)>> {
        let split = self.placed_halves(split, span, out)?;
        for (position, half) in halves.into_iter().enumerate() {
            let Some(local) = half else {
                continue;
            };
            let declared = self.body.local(local)?;
            let (declared_span, pointee) = match &declared.ty {
                Type::Reference { pointee, .. } => (declared.span, pointee.as_ref().clone()),
                _ => return None,
            };
            self.hold_addressed(local);
            let ty = self.module.addressed_type(&pointee, declared_span)?;
            let name = self.declare(local, declared_span);
            let value = SwiftExpression::Name(split.clone()).member(&position.to_string());
            out.push(if self.variable(local) {
                Statement::Var {
                    name,
                    ty: Some(ty),
                    value: Some(value),
                }
            } else {
                Statement::Let {
                    name,
                    ty: Some(ty),
                    value: Some(value),
                }
            });
        }
        Some(Vec::new())
    }

    /// `expression`, a half read of the pair `split_at` gives of a slice the crate reads the
    /// address of, as its `MutSlice`. `None` for any other expression.
    pub(super) fn placed_half(
        &mut self,
        expression: &'ir Expression,
        pointee: &Type,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::TupleField { base, index } = &expression.kind else {
            return None;
        };
        let split = split_call(base)?;
        if !self.module.addressed_slice(pointee) {
            return None;
        }
        Some(
            self.placed_halves(split, base.span, out)
                .map(|split| SwiftExpression::Name(split).member(&index.to_string())),
        )
    }

    /// The name of the pair of the halves `split` gives, each the `MutSlice` of its window.
    fn placed_halves(
        &mut self,
        (call, slice, middle): Split<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<String> {
        let Some(caller) = handed_location(call) else {
            self.module
                .error(span, "rydshift: a `split_at` without its caller location");
            return None;
        };
        let viewed = self.addressed(slice, Keeping::Elsewhere, out)?;
        let middle = self.value(middle, out)?;
        let location = self.caller_location(caller, span)?;
        let split = self.fresh("split");
        out.push(Statement::Let {
            name: split.clone(),
            ty: None,
            value: Some(
                viewed
                    .member("splitAtMut")
                    .call_with(vec![
                        Argument::unlabelled(middle),
                        Argument {
                            label: Some("at".to_owned()),
                            value: location,
                        },
                    ])
                    .tried(),
            ),
        });
        Some(split)
    }
}

/// A call of `split_at`, the slice it splits and where.
type Split<'ir> = (&'ir Call, &'ir Expression, &'ir Expression);

/// The `split_at` of a shared slice `expression` is.
fn split_call(expression: &Expression) -> Option<Split<'_>> {
    let ExpressionKind::Call { call, arguments } = &without_copy(expression.unscoped()).kind else {
        return None;
    };
    let [slice, middle] = arguments.as_slice() else {
        return None;
    };
    matches!(
        call.item,
        CallItem::Std(StdItem::Slice(SliceFunction::SplitAt))
    )
    .then_some((call, slice, middle))
}
