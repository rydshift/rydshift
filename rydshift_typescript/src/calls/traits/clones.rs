//! The `Clone` records of a vector, an array, a box and a `ManuallyDrop`, whose `clone_from`s
//! the runtime's records write as Rust's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `Clone` of `ty`, one of those this module makes, around its parts' `record`.
    pub(super) fn held_clone_record(
        &self,
        ty: &Type,
        record: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let mut operands = vec![record];
        let (namespace, function) = if let Type::Array { element, .. } = ty {
            // Elements that are `TrivialClone` are copied, as the library's specializations do; where a
            // copy is the value itself, nothing names the element type but the call's argument.
            if self.trivially_clone(element) {
                return Some(self.js.call_typed(
                    self.runtime_member(RuntimeValue::Vec, "CloneArrayCopies"),
                    vec![self.compile_type(element)],
                    self.copy_function(element, &[], span),
                ));
            } else {
                operands.extend(self.drop_function(element));
                (RuntimeValue::Vec, "CloneArray")
            }
        } else if let Type::Std(StdType::Vec, arguments) = ty {
            let element = arguments.first()?;
            if self.trivially_clone(element) {
                operands.extend(self.copy_function(element, &[], span));
                (RuntimeValue::Vec, "CloneCopies")
            } else {
                operands.extend(self.drop_function(element));
                (RuntimeValue::Vec, "CloneVec")
            }
        } else if let Type::Std(StdType::Box, arguments) = ty {
            match arguments.first()? {
                Type::Slice(element) => {
                    operands.extend(self.drop_function(element));
                    (RuntimeValue::Vec, "CloneBoxedSlice")
                }
                held => {
                    operands.extend(self.drop_function(held));
                    (RuntimeValue::Mem, "CloneBox")
                }
            }
        } else {
            // A `ManuallyDrop` derives `Clone`: its `clone_from` is the provided one.
            (RuntimeValue::Mem, "CloneProvided")
        };
        Some(
            self.js
                .call(self.runtime_member(namespace, function), operands),
        )
    }
}

/// Whether `ty`'s record of `Clone` is one `held_clone_record` makes.
pub(super) fn held_clone(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Array { .. } | Type::Std(StdType::Vec | StdType::Box | StdType::ManuallyDrop, _)
    )
}
