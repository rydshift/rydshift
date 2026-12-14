//! Ranges: of integers or `char`s the runtime's, each its own iterator, and of anything else
//! values, whose ends are compared by the impl of `PartialOrd` a call is handed. Every standard
//! `RangeBounds` impl is a runtime range, a range of references held as its values, `RangeFull`,
//! or a pair of bounds handled by `witnesses/ranges.rs`.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::Overflow;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::iterators::yielded;
use crate::types::stepped;

/// Whether a value of `ty` is a range of `usize` the runtime's `SliceBounds` reads, as a `drain`
/// takes one: any range of the standard library's, `..` among them.
pub(super) fn slice_bounds(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::RangeFull, _))
        || matches!(
            ty,
            Type::Std(
                StdType::Range
                    | StdType::RangeInclusive
                    | StdType::RangeFrom
                    | StdType::RangeTo
                    | StdType::RangeToInclusive
                    | StdType::RangeView,
                bounds
            ) if matches!(bounds.as_slice(), [Type::Int(IntType::Usize)])
        )
}

impl SwiftCodegen<'_> {
    /// The runtime's witness of `RangeBounds<bounded>` of `range`, a range of the standard
    /// library's: a borrow of what an end holds is the value, so a range of `&T` bounds a `T`.
    pub(crate) fn std_range_bounds(
        &self,
        range: &Type,
        bounded: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        if let Type::Std(StdType::RangeFull, _) = range {
            return Some(
                Runtime::RustRangeFull
                    .ty(Vec::new())
                    .member("RangeBounds", vec![self.swift_type(bounded, Some(span))?]),
            );
        }
        if let Type::Std(
            StdType::Range
            | StdType::RangeInclusive
            | StdType::RangeFrom
            | StdType::RangeTo
            | StdType::RangeToInclusive
            | StdType::RangeView,
            ends,
        ) = range
            && let [end] = ends.as_slice()
            && end.peel_references() == bounded.peel_references()
        {
            return Some(
                self.swift_type(range, Some(span))?
                    .member("RangeBounds", Vec::new()),
            );
        }
        if let Some(pair) = self.pair_range_bounds(range, bounded, span) {
            return pair;
        }
        // Every other impl of `RangeBounds` of the standard library's is of a range of borrows
        // of what it bounds, or of a pair of bounds of borrows of it, which the above match.
        self.error(
            span,
            "rydshift: the standard library's `RangeBounds` of a type it has none of",
        );
        None
    }
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn range_call(
        &mut self,
        function: RangeFunction,
        call: &'ir Call,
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
        // A range of integers or `char`s is the runtime's iterator, which compares its own ends.
        let steps = arguments
            .first()
            .is_some_and(|receiver| yielded(receiver.ty.peel_references()).is_some());
        Some(match function {
            RangeFunction::Contains(_) | RangeFunction::IsEmpty(_) if !steps => {
                return self.compared(function, call, arguments, first, values.next(), span);
            }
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
            // `start..=end` is made by `RangeInclusive::new`, and the others by their ends.
            RangeFunction::Inclusive
            | RangeFunction::From
            | RangeFunction::To
            | RangeFunction::ToInclusive => SwiftExpression::TypeName(self.ty(output, span)?)
                .call(std::iter::once(first).chain(values).collect()),
        })
    }

    /// `contains` or `is_empty` of `range`, of values the runtime does not step, by the impl of
    /// `PartialOrd` of its ends the call is handed: an item of another type is refused.
    fn compared(
        &self,
        function: RangeFunction,
        call: &Call,
        arguments: &[Expression],
        range: SwiftExpression,
        item: Option<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let ranged = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references());
        let (Some(ranged), Some(proof)) = (ranged, call.proofs.first()) else {
            self.module.error(
                span,
                "rydshift: a range compared without its ends or the `PartialOrd` of them",
            );
            return None;
        };
        match function {
            RangeFunction::IsEmpty(_) => {
                let compared = SwiftExpression::Metatype(self.module.witness_type(proof, span)?);
                Some(range.member("isEmpty").call(vec![compared]).tried())
            }
            RangeFunction::Contains(_) => {
                let end = if let Type::Std(_, ends) = ranged {
                    ends.first()
                } else {
                    None
                };
                let (Some(item), Some(_given), Some(end)) = (item, arguments.get(1), end) else {
                    self.module
                        .error(span, "rydshift: `contains` of a range without its item");
                    return None;
                };
                let Some(item_proof) = call.proofs.get(1) else {
                    self.module.error(
                        span,
                        "rydshift: a heterogeneous range comparison without both impls",
                    );
                    return None;
                };
                let bounds = self.module.std_range_bounds(ranged, end, span)?;
                let mut values = vec![range, item];
                values.extend(self.module.contains_comparison(proof, span)?);
                values.extend(self.module.contains_comparison(item_proof, span)?);
                Some(
                    SwiftExpression::TypeName(bounds)
                        .member("contains")
                        .call(values)
                        .tried(),
                )
            }
            RangeFunction::Inclusive
            | RangeFunction::From
            | RangeFunction::To
            | RangeFunction::ToInclusive
            | RangeFunction::Start
            | RangeFunction::End
            | RangeFunction::IntoInner => {
                self.module.error(
                    span,
                    "rydshift: a range's function that compares nothing compared its ends",
                );
                None
            }
        }
    }
}
