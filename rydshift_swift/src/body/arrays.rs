//! An array repeat, `[value; length]`: the value evaluated once and copied into each element, or
//! a constant evaluated again for each, as Rust repeats one that is not `Copy`.

use rydshift_ir::expression::{Expression, RepeatedValue};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::ArrayLength;

use super::Lowering;
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
use crate::types::holds_remade;

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn repeat(
        &mut self,
        value: &'ir Expression,
        length: &'ir ArrayLength,
        each: RepeatedValue,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let int = SwiftType::named("Swift", &["Int"]);
        let count = match length {
            ArrayLength::Constant(length) => SwiftExpression::Typed {
                literal: Literal::Integer {
                    magnitude: u128::from(*length),
                    negative: false,
                },
                ty: int.clone(),
            },
            // A const parameter's `usize`, which Swift counts elements in an `Int` of.
            ArrayLength::Parameter(id) => SwiftExpression::TypeName(int.clone())
                .call(vec![self.module.const_value(id, span)?]),
            // A length generic code computes is computed where the array is made.
            ArrayLength::Computed(computed) => SwiftExpression::TypeName(int.clone())
                .call(vec![self.value(&computed.expression, out)?]),
        };
        let element = self.ty(&value.ty, span)?;
        match each {
            // Evaluated once, even for no elements, and each element a copy of it.
            RepeatedValue::Copied => {
                let repeated = self.held_operand(value, out)?;
                let repeated = self.spill_typed(repeated, &value.ty, span, out)?;
                // A closure a copy makes again is made again for each element, which Swift's
                // repeat would share.
                if holds_remade(&value.ty) {
                    let mut body = Vec::new();
                    let copy = self.copy_of(repeated, &value.ty, &[], span, &mut body)?;
                    body.push(Statement::Return(Some(copy)));
                    return Some(each_position(count, int, element, body));
                }
                Some(SwiftExpression::Call {
                    callee: Box::new(SwiftExpression::TypeName(SwiftType::Named {
                        path: vec!["Swift".to_owned(), "Array".to_owned()],
                        arguments: vec![element],
                    })),
                    arguments: vec![
                        Argument {
                            label: Some("repeating".to_owned()),
                            value: repeated,
                        },
                        Argument {
                            label: Some("count".to_owned()),
                            value: count,
                        },
                    ],
                })
            }
            RepeatedValue::Evaluated => {
                let mut body = Vec::new();
                let made = self.value(value, &mut body)?;
                body.push(Statement::Return(Some(made)));
                Some(each_position(count, int, element, body))
            }
        }
    }
}

/// The elements `body` makes, once for each position below `count`.
fn each_position(
    count: SwiftExpression,
    int: SwiftType,
    element: SwiftType,
    body: Vec<Statement>,
) -> SwiftExpression {
    let positions = SwiftExpression::Binary {
        operator: "..<",
        lhs: Box::new(SwiftExpression::Typed {
            literal: Literal::Integer {
                magnitude: 0,
                negative: false,
            },
            ty: int.clone(),
        }),
        rhs: Box::new(count),
    };
    positions
        .member("map")
        .call(vec![SwiftExpression::Closure {
            params: vec![("_".to_owned(), int)],
            throws: Some(panics()),
            output: element,
            body,
        }])
        .tried()
}
