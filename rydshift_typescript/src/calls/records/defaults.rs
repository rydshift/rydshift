//! The record a `Default` of a type of the standard library's is made of.

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{ArrayLength, Ty, Type};

impl<'a> TsCodegen<'_, 'a> {
    /// The value of a `Default` that asks none of what it holds: an empty `str` or slice, borrowed
    /// or boxed, which a box is as it holds, and `[T; 0]`.
    pub(super) fn empty_default(&self, ty: &Type, span: SpanId) -> Option<JsExpression<'a>> {
        match ty {
            Type::Reference { pointee, .. }
                if matches!(pointee.peel_references(), Type::Str | Type::Slice(_)) =>
            {
                Some(self.default_value(ty, span))
            }
            // Boxed text held as a cell is empty in no buffer, and dangles.
            Type::Std(StdType::Box, _) if self.boxed_text_cell(ty) => Some(self.js.call(
                self.runtime_member(RuntimeValue::Str, "boxedText"),
                [self.js.string("")],
            )),
            Type::Std(StdType::Box, held)
                if let Some(inner @ (Type::Str | Type::Slice(_))) = held.first() =>
            {
                Some(self.default_value(
                    &Type::Reference {
                        mutable: false,
                        pointee: Ty::new(inner.clone()),
                    },
                    span,
                ))
            }
            Type::Array {
                length: ArrayLength::Constant(0),
                ..
            } => Some(self.js.array([])),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => None,
        }
    }
}
