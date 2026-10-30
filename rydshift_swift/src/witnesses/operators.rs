//! The witnesses of the standard library's impls of the operator traits: the runtime's, of a
//! span or a point of time, each a caseless enum of the operator's method.

use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of the impl of `op` the standard library has for `ty` with `other` on its
    /// right: `RustDuration.Add` of `Duration + Duration`.
    pub(crate) fn operator_witness(
        &self,
        op: BinaryOp,
        ty: &Type,
        other: Option<&Type>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let named = match op {
            BinaryOp::Add => "Add",
            BinaryOp::Sub => "Sub",
            BinaryOp::Mul => "Mul",
            BinaryOp::Div => "Div",
            BinaryOp::Rem
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => {
                return self.unsupported(Some(span), &format!("the standard library's `{op:?}`"));
            }
        };
        let duration = |ty: &Type| matches!(ty, Type::Std(StdType::Duration, _));
        let point = match ty {
            Type::Std(StdType::Duration, _) => Some(Runtime::RustDuration),
            Type::Std(StdType::Instant, _) if matches!(op, BinaryOp::Add | BinaryOp::Sub) => {
                Some(Runtime::Instant)
            }
            Type::Std(StdType::SystemTime, _) if matches!(op, BinaryOp::Add | BinaryOp::Sub) => {
                Some(Runtime::SystemTime)
            }
            // `u32 * Duration` multiplies as `Duration * u32` does.
            Type::Int(IntType::U32) if op == BinaryOp::Mul && other.is_some_and(duration) => {
                Some(Runtime::RustDuration)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Slice(_)
            | Type::Array { .. }
            | Type::Tuple(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => None,
        };
        match point {
            Some(runtime) => Some(runtime_type(runtime, Vec::new()).member(named, Vec::new())),
            None => self.unsupported(
                Some(span),
                &format!("the standard library's `{named}` of this type"),
            ),
        }
    }
}
