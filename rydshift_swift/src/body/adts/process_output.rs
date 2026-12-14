//! A finished child's `Output`: the runtime's struct of its status and the bytes of each stream,
//! built from its fields in the order Rust declares them and taken apart field by field.

use rydshift_ir::expression::{Expression, StdField};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type, Tys};

use super::standard::std_field_member;
use crate::body::Lowering;
use crate::body::patterns::Matched;
use crate::swift::{Argument, Expression as SwiftExpression};

/// The type of a field of `Output`: its status, or the bytes of a stream; none for a field of
/// another struct.
pub(in crate::body) fn output_field_type(field: StdField) -> Option<Type> {
    match field {
        StdField::OutputStatus => Some(Type::Std(
            StdType::Process(ProcessType::ExitStatus),
            Tys::new(Vec::new()),
        )),
        StdField::OutputStdout | StdField::OutputStderr => Some(Type::Std(
            StdType::Vec,
            Tys::new(vec![Type::Int(IntType::U8)]),
        )),
        StdField::RangeStart
        | StdField::RangeEnd
        | StdField::ReverseValue
        | StdField::WrappingValue
        | StdField::MaybeUninitValue
        | StdField::SaturatingValue
        | StdField::AssertUnwindSafeValue
        | StdField::SendErrorValue => None,
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `Output { status, stdout, stderr }`, of `values` in the order Rust declares its fields.
    pub(super) fn made_output(
        &mut self,
        fields: &'ir [Expression],
        values: Vec<SwiftExpression>,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if fields.len() != 3 {
            self.module.error(
                span,
                "rydshift: an `Output` built without each of its fields",
            );
            return None;
        }
        let mut arguments = Vec::new();
        for (index, value) in values.into_iter().enumerate() {
            let Some(member) = StdField::of_output(index).and_then(std_field_member) else {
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

    /// What a pattern of `Output` asks of `place`: each field's pattern of the member that holds
    /// it.
    pub(super) fn output_pattern(
        &mut self,
        fields: &'ir [(usize, Pattern)],
        place: SwiftExpression,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        for (index, pattern) in fields {
            let field = StdField::of_output(*index);
            let member = field.and_then(std_field_member);
            let (Some(member), Some(field_type)) = (member, field.and_then(output_field_type))
            else {
                self.module.error(
                    span,
                    "rydshift: a pattern of a field `Output` does not have",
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
