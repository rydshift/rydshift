//! `range` of a `BTreeMap` or a `BTreeSet`: the runtime's search between the ends of a range of
//! the standard library's, which the range is asked by its `RangeBounds`.

use rydshift_ir::call::Call;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// A call of `range` or `range_mut`: the call, what it is handed, and what it gives.
#[derive(Clone, Copy)]
pub(super) struct RangeCall<'c> {
    pub(super) call: &'c Call,
    pub(super) arguments: &'c [Expression],
    pub(super) output: &'c Type,
}

impl Lowering<'_, '_> {
    /// `range` of a tree by a range of its keys, `values` the two evaluated: the ends compared by
    /// the `PartialOrd` and `PartialEq` the call is handed. The range is the call's, so it is
    /// dropped once the search is done, and as it panics.
    pub(super) fn tree_range(
        &mut self,
        method: &str,
        values: Vec<SwiftExpression>,
        range: RangeCall<'_>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let RangeCall {
            call,
            arguments,
            output,
        } = range;
        let key = if let Some(Type::Std(_, parts)) =
            arguments.first().map(|tree| tree.ty.peel_references())
        {
            parts.first()
        } else {
            None
        };
        let mut values = values.into_iter();
        let (Some(receiver), Some(range), Some(given), Some(_key), Some(compared)) = (
            values.next(),
            values.next(),
            arguments.get(1),
            key,
            call.proofs.first(),
        ) else {
            self.module.error(
                span,
                "rydshift: a range of a tree without its range or what compares its ends",
            );
            return None;
        };
        let bounds = self.module.std_range_bounds(
            given.ty.peel_references(),
            &compared.trait_ref.self_ty,
            span,
        )?;
        let ordered = self.handed(call, StdTrait::PartialOrd, span)?;
        let comparing = self.handed(call, StdTrait::PartialEq, span)?;
        let searching = self.handed(call, StdTrait::Ord, span)?;
        let borrowing = self.handed(call, StdTrait::View(ViewTrait::Borrow), span)?;
        // The tree is evaluated before the range, which its ends are read from twice.
        let receiver = if self.settled(&receiver) {
            receiver
        } else {
            self.spill(receiver, out)
        };
        let range = if self.settled(&range) {
            range
        } else {
            self.spill(range, out)
        };
        let coerced = matches!(
            given.kind,
            ExpressionKind::Coerce {
                kind: CoercionKind::RangeBounds { .. },
                ..
            }
        );
        let ends = coerced.then(|| {
            let read = range.clone().member("bounds").call(Vec::new()).tried();
            self.spill(read, out)
        });
        let end = |name: &str, index: &str| match &ends {
            Some(ends) => ends.clone().member(index),
            None => SwiftExpression::TypeName(bounds.clone())
                .member(name)
                .call(vec![range.clone()])
                .tried(),
        };
        let searched = receiver
            .member(method)
            .call(vec![
                end("startBound", "0"),
                end("endBound", "1"),
                ordered,
                comparing,
                searching,
                borrowing,
            ])
            .tried();
        let dropped = if coerced || matches!(given.ty, Type::Reference { .. }) {
            Vec::new()
        } else {
            self.module.drop_value(&given.ty, range, span)?
        };
        if dropped.is_empty() {
            return Some(searched);
        }
        let closure = |output: SwiftType, body: Vec<Statement>| SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output,
            body,
        };
        Some(
            Runtime::Panics
                .value()
                .member("withCleanup")
                .call(vec![
                    closure(
                        self.ty(output, span)?,
                        vec![Statement::Return(Some(searched))],
                    ),
                    closure(SwiftType::unit(), dropped),
                ])
                .tried(),
        )
    }
}
