//! `range` of a `BTreeMap` or a `BTreeSet`: the runtime's search between the ends of a range of
//! the standard library's, which the range is asked by its `RangeBounds`.

use rydshift_ir::call::Call;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl Lowering<'_, '_> {
    /// `range` of a tree by a range of its keys, `values` the two evaluated: the ends compared by
    /// the `PartialOrd` and `PartialEq` the call is handed. The range is the call's, so it is
    /// dropped once the search is done, and as it panics.
    pub(super) fn tree_range(
        &mut self,
        values: Vec<SwiftExpression>,
        call: &Call,
        arguments: &[Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let key = match arguments.first().map(|tree| tree.ty.peel_references()) {
            Some(Type::Std(_, parts)) => parts.first(),
            Some(_) | None => None,
        };
        let mut values = values.into_iter();
        let (Some(receiver), Some(range), Some(given), Some(key), Some(compared)) = (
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
        if let ExpressionKind::Coerce {
            kind: CoercionKind::RangeBounds { .. },
            operand,
        } = &given.kind
            && self.module.has_glue(&operand.ty, span)?
        {
            return self
                .module
                .unsupported(Some(span), "a range with a destructor used to range a tree");
        }
        if compared.trait_ref.self_ty.peel_references() != key.peel_references() {
            return self.module.unsupported(
                Some(span),
                "a range of a tree's keys by bounds of another type",
            );
        }
        let bounds = self.module.std_range_bounds(
            given.ty.peel_references(),
            &compared.trait_ref.self_ty,
            span,
        )?;
        let ordered = self.handed(call, StdTrait::PartialOrd, span)?;
        let comparing = self.handed(call, StdTrait::PartialEq, span)?;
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
        let end = |name: &str| {
            SwiftExpression::TypeName(bounds.clone())
                .member(name)
                .call(vec![range.clone()])
                .tried()
        };
        let searched = receiver
            .member("range")
            .call(vec![end("startBound"), end("endBound"), ordered, comparing])
            .tried();
        let dropped = if matches!(given.ty, Type::Reference { .. }) {
            Vec::new()
        } else {
            self.module.drop_value(&given.ty, range, span)?
        };
        if dropped.is_empty() {
            return Some(searched);
        }
        let closure = |output: SwiftType, body: Vec<Statement>| SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panic_type()),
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
