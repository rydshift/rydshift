//! `array::from_fn`: the closure called at each index from zero, in order, by the runtime's
//! `Arrays.fromFn`; where a call panics, the elements made before it are dropped in order, as
//! the guard of Rust's `from_fn` drops them, and the closure as `from_fn` ends.

use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{ArrayLength, Type};

use super::iterators::owning::Called;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// `array::from_fn` handed `arguments`, its closure, making `output`.
    pub(super) fn array_from_fn(
        &mut self,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Array { element, length } = output else {
            self.module
                .error(span, "rydshift: `array::from_fn` making what is no array");
            return None;
        };
        let count = self.array_length_value(length, span, out)?;
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        let Some(make) = values.into_iter().next() else {
            self.module
                .error(span, "rydshift: `array::from_fn` without its closure");
            return None;
        };
        let mut handed = vec![count, make];
        if self.module.has_glue(element, span)? {
            handed.push(self.module.dropping_closure(element, span)?);
        }
        let made = SwiftExpression::TypeName(Runtime::Arrays.ty(vec![self.ty(element, span)?]))
            .member("fromFn")
            .call(handed)
            .tried();
        if owned.is_empty() {
            return Some(made);
        }
        self.dropping_after_made(made, owned, output, span)
    }

    /// An array's `length` as the `UInt` a call of the runtime is handed: a constant, a const
    /// parameter's value, or what generic code computes where the array is made.
    pub(super) fn array_length_value(
        &mut self,
        length: &'ir ArrayLength,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        Some(match length {
            ArrayLength::Constant(count) => SwiftExpression::Typed {
                literal: Literal::Integer {
                    magnitude: u128::from(*count),
                    negative: false,
                },
                ty: SwiftType::named("Swift", &["UInt"]),
            },
            ArrayLength::Parameter(param) => self.module.const_value(param, span)?,
            ArrayLength::Computed(computed) => self.value(&computed.expression, out)?,
        })
    }
}
