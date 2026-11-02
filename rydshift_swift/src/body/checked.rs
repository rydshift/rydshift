//! Integer operators that can panic, with the location Rust reports.

use rydshift_ir::operator::Overflow;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::IntType;

use super::Lowering;
use super::operators::{Arithmetic, infix, integer};
use crate::swift::{Argument, Expression as SwiftExpression};

impl Lowering<'_, '_> {
    pub(super) fn integer_arithmetic(
        &mut self,
        op: Arithmetic,
        left: SwiftExpression,
        right: SwiftExpression,
        int: IntType,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let wraps = match self.overflow() {
            Overflow::Checked => false,
            Overflow::Wrapping | Overflow::Unchecked => true,
        };
        // On the author's word that nothing divides by zero or overflows, a division is Swift's
        // own; without overflow checks Rust's still panics, so only `unchecked` drops the check.
        let unchecked = matches!(self.overflow(), Overflow::Unchecked);
        match op {
            Arithmetic::Div if unchecked => {
                self.caller_consumed |= caller.is_some();
                return Some(infix("/", left, right));
            }
            Arithmetic::Rem if unchecked => {
                self.caller_consumed |= caller.is_some();
                return Some(infix("%", left, right));
            }
            Arithmetic::Add if wraps => {
                self.caller_consumed |= caller.is_some();
                return Some(infix("&+", left, right));
            }
            Arithmetic::Sub if wraps => {
                self.caller_consumed |= caller.is_some();
                return Some(infix("&-", left, right));
            }
            Arithmetic::Mul if wraps => {
                self.caller_consumed |= caller.is_some();
                return Some(infix("&*", left, right));
            }
            Arithmetic::Shl if wraps => {
                self.caller_consumed |= caller.is_some();
                return Some(integer(int).member("wrappingShl").call(vec![left, right]));
            }
            Arithmetic::Shr if wraps => {
                self.caller_consumed |= caller.is_some();
                return Some(integer(int).member("wrappingShr").call(vec![left, right]));
            }
            Arithmetic::BitAnd => return Some(infix("&", left, right)),
            Arithmetic::BitOr => return Some(infix("|", left, right)),
            Arithmetic::BitXor => return Some(infix("^", left, right)),
            Arithmetic::Add
            | Arithmetic::Sub
            | Arithmetic::Mul
            | Arithmetic::Div
            | Arithmetic::Rem
            | Arithmetic::Shl
            | Arithmetic::Shr => {}
        }
        let Some(caller) = caller else {
            self.module.error(
                span,
                "rydshift: a checked operator without its caller location",
            );
            return None;
        };
        let location = self.caller_location(caller, span)?;
        let checked = |name: &str, left, right, location: SwiftExpression| {
            integer(int)
                .member(name)
                .call_with(vec![
                    Argument::unlabelled(left),
                    Argument::unlabelled(right),
                    Argument {
                        label: Some("at".to_owned()),
                        value: location,
                    },
                ])
                .tried()
        };
        Some(match op {
            Arithmetic::Add => checked("add", left, right, location),
            Arithmetic::Sub => checked("sub", left, right, location),
            Arithmetic::Mul => checked("mul", left, right, location),
            Arithmetic::Shl => checked("shl", left, right, location),
            Arithmetic::Shr => checked("shr", left, right, location),
            // A zero divisor, and the one quotient that overflows, panic whatever the build
            // checks.
            Arithmetic::Div => checked("div", left, right, location),
            Arithmetic::Rem => checked("rem", left, right, location),
            Arithmetic::BitAnd | Arithmetic::BitOr | Arithmetic::BitXor => return None,
        })
    }
}
