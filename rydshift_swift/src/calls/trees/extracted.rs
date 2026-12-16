//! `extract_if` of a `BTreeMap` or a `BTreeSet`: the runtime's walk from the start of a range of
//! the standard library's, which checks each key against its end by the keys' `PartialOrd`.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl Lowering<'_, '_> {
    /// `extract_if` of a tree, `values` the tree, the range and the closure evaluated. The
    /// iterator holds the range, which it drops when it is dropped, after the closure.
    pub(super) fn tree_extract_if(
        &mut self,
        method: &str,
        values: Vec<SwiftExpression>,
        call: &Call,
        arguments: &[Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = values.into_iter();
        let (Some(receiver), Some(range), Some(closure), Some(given), Some(compared)) = (
            values.next(),
            values.next(),
            values.next(),
            arguments.get(1),
            call.proofs.first(),
        ) else {
            self.module.error(
                span,
                "rydshift: a tree's `extract_if` without its range, its closure or what orders its keys",
            );
            return None;
        };
        let ordered = self.handed(call, StdTrait::PartialOrd, span)?;
        let ends = self.range_ends(
            receiver,
            range,
            given,
            &compared.trait_ref.self_ty,
            span,
            out,
        )?;
        let dropped = self.range_drop(ends.range, given, ends.coerced, span)?;
        let mut handed = vec![ends.start, ends.end, closure, ordered];
        if !dropped.is_empty() {
            handed.push(SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: dropped,
            });
        }
        Some(ends.receiver.member(method).call(handed).tried())
    }
}
