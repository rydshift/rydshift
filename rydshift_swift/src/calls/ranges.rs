//! Ranges of integers, which are the runtime's, and their own iterators.

use rydshift_ir::expression::Expression;
use rydshift_ir::operator::Overflow;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::stepped;

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn range_call(
        &mut self,
        function: RangeFunction,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(first) = values.next() else {
            self.module
                .error(span, "rydshift: a range's function without its range");
            return None;
        };
        Some(match function {
            // `start..=end` is made by `RangeInclusive::new`.
            RangeFunction::Inclusive => SwiftExpression::TypeName(self.ty(output, span)?)
                .call(std::iter::once(first).chain(values).collect()),
            RangeFunction::Contains(_) => first.member("contains").call(values.collect()),
            RangeFunction::IsEmpty(_) => first.member("isEmpty"),
            RangeFunction::Start => first.member("start"),
            RangeFunction::End => first.member("end"),
            RangeFunction::IntoInner => {
                let range = self.spill(first, out);
                SwiftExpression::Tuple(vec![range.clone().member("start"), range.member("end")])
            }
            // `start..` steps on as the program checks overflow, as `Step::forward` inherits it.
            RangeFunction::From
                if let Type::Std(StdType::RangeFrom, bounds) = output
                    && bounds.first().is_some_and(stepped) =>
            {
                let checks = match self.overflow() {
                    Overflow::Checked => "checked",
                    Overflow::Wrapping | Overflow::Unchecked => "wrapping",
                };
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .call(vec![first, Runtime::OverflowChecks.value().member(checks)])
            }
            RangeFunction::From | RangeFunction::To | RangeFunction::ToInclusive => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `{function:?}` range"),
                );
            }
        })
    }
}
