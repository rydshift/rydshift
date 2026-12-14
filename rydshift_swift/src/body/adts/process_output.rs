//! A finished child's `Output` and a running `Child`: the runtime's structs, taken apart field by
//! field, the `Output` also built from its fields in the order Rust declares them.

use rydshift_ir::expression::{Expression, StdField};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::standard::std_field_member;
use crate::body::Lowering;
use crate::body::patterns::Matched;
use crate::swift::{Argument, Expression as SwiftExpression};

impl<'ir> Lowering<'ir, '_> {
    /// `Output { status, stdout, stderr }`, of `values` in the order Rust declares its fields.
    pub(super) fn made_process(
        &mut self,
        held: ProcessType,
        fields: &'ir [Expression],
        values: Vec<SwiftExpression>,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if fields.len() != StdField::process_fields(held).len() {
            self.module.error(
                span,
                "rydshift: an `Output` built without each of its fields",
            );
            return None;
        }
        let mut arguments = Vec::new();
        for (index, value) in values.into_iter().enumerate() {
            let Some(member) = StdField::of_process(held, index).and_then(std_field_member) else {
                self.module.error(
                    span,
                    "rydshift: an `Output` built of a field it does not have",
                );
                return None;
            };
            arguments.push(Argument {
                label: Some(member.to_owned()),
                value,
            });
        }
        Some(SwiftExpression::Call {
            callee: Box::new(SwiftExpression::TypeName(self.ty(ty, span)?)),
            arguments,
        })
    }

    /// What a pattern of `held` asks of `place`: each field's pattern of the member that holds it.
    pub(super) fn process_pattern(
        &mut self,
        held: ProcessType,
        fields: &'ir [(usize, Pattern)],
        place: SwiftExpression,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        for (index, pattern) in fields {
            let field = StdField::of_process(held, *index);
            let member = field.and_then(std_field_member);
            let (Some(member), Some(field_type)) = (member, field.and_then(StdField::process_type))
            else {
                self.module.error(
                    span,
                    "rydshift: a pattern of a field the finished or running child does not have",
                );
                return None;
            };
            self.pattern(
                pattern,
                place.clone().member(member),
                &field_type,
                span,
                matched,
            )?;
        }
        Some(())
    }
}
