//! The shared slice at a range of a slice whose address the crate reads, kept as the `MutSlice`
//! of where it lies.

use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::{CallerLocation, SpanId};

use super::ranges::Lent;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// The shared slice at the range `index` of `base`, a reference to a slice the crate reads
    /// the address of, as the `MutSlice` of where it lies (`body/addressed_references.rs`).
    pub(crate) fn viewed_range(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        caller: Option<CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let location = match caller {
            Some(caller) => Some(self.caller_location(caller, span)?),
            None => None,
        };
        self.kept_operands.push(base);
        let viewed = self.sliced(base, index, Lent::Viewed, location, span, out);
        self.kept_operands.retain(|kept| !std::ptr::eq(*kept, base));
        viewed
    }
}
