//! `let (head, tail) = slice.split_at(middle);` where the crate reads where the halves lie: each
//! half is the `MutSlice` of the elements it holds, a window of the slice it was split from.

use rydshift_ir::call::CallItem;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::located::handed_location;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::symbol::LocalId;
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
        let ExpressionKind::Call { call, arguments } = &without_copy(initializer.unscoped()).kind
        else {
            return None;
        };
        if !matches!(
            call.item,
            CallItem::Std(StdItem::Slice(SliceFunction::SplitAt))
        ) {
            return None;
        }
        let [slice, middle] = arguments.as_slice() else {
            return None;
        };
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
        Some(self.split_halves(halves, call, slice, middle, span, out))
    }

    /// The halves of `slice` at `middle`, each bound to its local as a window of `slice`'s
    /// `MutSlice`, which panics where the middle is past the end.
    fn split_halves(
        &mut self,
        halves: [Option<LocalId>; 2],
        call: &rydshift_ir::call::Call,
        slice: &'ir Expression,
        middle: &'ir Expression,
        span: rydshift_ir::symbol::SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(LocalId, String)>> {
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
}
