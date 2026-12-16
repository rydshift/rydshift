//! What a leaked box gives: the mutable borrow of what it held, for good.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::mutable_reference_is_object;

impl<'ir> Lowering<'ir, '_> {
    /// `Box::leak` of `value`, the box `arguments` holds: the box, which nothing else names, is
    /// the place borrowed.
    pub(super) fn leaked_box(
        &mut self,
        value: SwiftExpression,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let held = match arguments.first().map(|argument| &argument.ty) {
            Some(Type::Std(StdType::Box, held)) => held.first(),
            Some(_) | None => None,
        };
        Some(match held {
            // A box of a function is its `Owning`, which the borrow reaches in a place that
            // holds it, nothing else naming it.
            Some(held) if self.module.callable_signature(held).is_some() => {
                let leaked = self.fresh("leaked");
                out.push(Statement::Var {
                    name: leaked.clone(),
                    ty: None,
                    value: Some(value),
                });
                self.place_reference(SwiftExpression::Name(leaked), held, span)?
            }
            Some(held) if mutable_reference_is_object(held) => value.member("value"),
            Some(Type::Slice(_)) => Runtime::MutSlice.value().call_labelled("boxed", value),
            Some(held) => {
                let leaked = self.fresh("leaked");
                out.push(Statement::Let {
                    name: leaked.clone(),
                    ty: None,
                    value: Some(value),
                });
                self.place_reference(SwiftExpression::Name(leaked).member("value"), held, span)?
            }
            None => {
                self.module
                    .error(span, "rydshift: Box::leak of what is no box");
                return None;
            }
        })
    }
}
