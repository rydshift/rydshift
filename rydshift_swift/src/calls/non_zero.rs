//! `num::NonZero`'s own functions. A `NonZero` is the integer it holds, so `get` gives the value
//! as it is, and `new` and `TryFrom` give it where it is not zero and what Rust's give of a zero
//! otherwise: `None`, and `TryFromIntError(Zero)`.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::non_zero::NonZeroFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};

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
        let value = self.one(arguments, span, out)?;
        let integer = arguments.first().map(|argument| &argument.ty)?;
        let (spilled, held, zero) = match function {
            NonZeroFunction::Get => return Some(value),
            NonZeroFunction::New => {
                let spilled = self.spill_typed(value, integer, span, out)?;
                (
                    spilled.clone(),
                    spilled,
                    SwiftExpression::Literal(Literal::Nil),
                )
            }
            NonZeroFunction::TryFrom => {
                let spilled = self.spill_typed(value, integer, span, out)?;
                let error = SwiftExpression::TypeName(Runtime::TryFromIntError.ty(Vec::new()))
                    .call(vec![SwiftExpression::Implicit("zero".to_owned())]);
                (
                    spilled.clone(),
                    SwiftExpression::Implicit("ok".to_owned()).call(vec![spilled]),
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
