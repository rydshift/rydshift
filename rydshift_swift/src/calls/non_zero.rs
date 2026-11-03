//! `num::NonZero`'s own functions. A `NonZero` is the integer it holds, so `get` gives the value
//! as it is, and so does what the standard library makes of an integer it proves is not zero;
//! `new` and `TryFrom` give it where it is not zero and what Rust's give of a zero otherwise:
//! `None`, and `TryFromIntError(Zero)`. `midpoint`, `div_ceil` and `from_str_radix` are the
//! runtime's, and an unsigned integer divided by a `NonZero` is Swift's own division, which
//! never traps there.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::non_zero::NonZeroFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::operators::infix;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::integer;

/// A function of `NonZero` that checks the integer it is handed for a zero.
#[derive(Clone, Copy)]
enum Checked {
    /// `new`, which gives `None` of a zero.
    New,
    /// `TryFrom`, which gives `TryFromIntError(Zero)` of one.
    TryFrom,
}

impl<'ir> Lowering<'ir, '_> {
    /// `function` of the integer `arguments` holds, giving `output`.
    pub(super) fn non_zero_call(
        &mut self,
        function: NonZeroFunction,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (member, int, panics) = match function {
            // The integer itself, which cannot panic: a caller's location Rust's `Into` tracks is
            // handed to nothing.
            NonZeroFunction::Get | NonZeroFunction::Proven => {
                self.caller_consumed = true;
                return self.one(arguments, span, out);
            }
            NonZeroFunction::Quotient(_) => return self.divided("/", arguments, span, out),
            NonZeroFunction::Remainder(_) => return self.divided("%", arguments, span, out),
            NonZeroFunction::New => {
                return self.checked_non_zero(Checked::New, arguments, output, span, out);
            }
            NonZeroFunction::TryFrom => {
                return self.checked_non_zero(Checked::TryFrom, arguments, output, span, out);
            }
            NonZeroFunction::Midpoint(int) => ("nonZeroMidpoint", int, false),
            NonZeroFunction::DivCeil(int) => ("nonZeroDivCeil", int, false),
            NonZeroFunction::Ilog2(int) => ("nonZeroIlog2", int, false),
            NonZeroFunction::Ilog10(int) => ("nonZeroIlog10", int, false),
            // A radix outside two to 36 panics where the integer's parse checks it.
            NonZeroFunction::FromStrRadix(int) => ("nonZeroFromStrRadix", int, true),
        };
        let values = self.operands(arguments.iter(), out)?;
        let called = SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(int)]))
            .member(member)
            .call(values);
        Some(if panics { called.tried() } else { called })
    }

    /// `lhs operator rhs` of an unsigned integer and the integer of a `NonZero`, `arguments`: Swift's
    /// own, which traps only on a zero divisor.
    fn divided(
        &mut self,
        operator: &'static str,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let (Some(lhs), Some(rhs)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: a division by a `NonZero` without its operands",
            );
            return None;
        };
        Some(infix(operator, lhs, rhs))
    }

    /// `new` or `TryFrom` of the integer `arguments` holds: the value where it is not zero, and
    /// what Rust's give of a zero where it is.
    fn checked_non_zero(
        &mut self,
        checked: Checked,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let value = self.one(arguments, span, out)?;
        let integer = arguments.first().map(|argument| &argument.ty)?;
        let spilled = self.spill_typed(value, integer, span, out)?;
        let (held, zero) = match checked {
            Checked::New => (spilled.clone(), SwiftExpression::Literal(Literal::Nil)),
            Checked::TryFrom => {
                let error = SwiftExpression::TypeName(Runtime::TryFromIntError.ty(Vec::new()))
                    .call(vec![SwiftExpression::Implicit("zero".to_owned())]);
                (
                    SwiftExpression::Implicit("ok".to_owned()).call(vec![spilled.clone()]),
                    SwiftExpression::Implicit("err".to_owned()).call(vec![error]),
                )
            }
        };
        let made = self.fresh("nonZero");
        out.push(Statement::Let {
            name: made.clone(),
            ty: Some(self.named_ty(output, span)?),
            value: None,
        });
        out.push(Statement::If {
            condition: SwiftExpression::Binary {
                operator: "==",
                lhs: Box::new(spilled),
                rhs: Box::new(SwiftExpression::Literal(Literal::Integer {
                    magnitude: 0,
                    negative: false,
                })),
            },
            then: vec![Statement::Assign {
                target: SwiftExpression::name(&made),
                value: zero,
            }],
            otherwise: Some(vec![Statement::Assign {
                target: SwiftExpression::name(&made),
                value: held,
            }]),
        });
        Some(SwiftExpression::name(&made))
    }
}
