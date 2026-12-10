//! `as` casts between primitives, as Rust's are: an integer is truncated or extended to the
//! width it is cast to, a float rounds to the nearest float or saturates to an integer, and an
//! enum without fields is its discriminant.

use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::Lowering;
use crate::SwiftCodegen;
use crate::items::adts::DISCRIMINANT;
use crate::runtime::Runtime;
use crate::swift::{
    Expression as SwiftExpression, Generic, Requirement, Statement, Type as SwiftType,
};
use crate::types::{float, integer};

impl<'ir> Lowering<'ir, '_> {
    /// `operand as target`.
    pub(crate) fn cast(
        &mut self,
        operand: &'ir Expression,
        target: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let value = self.value(operand, out)?;
        let (generics, requirements) = match &self.machine_scope {
            Some(scope) => (scope.generics.as_slice(), scope.requirements.as_slice()),
            None => (&[][..], &[][..]),
        };
        self.module
            .cast_value(value, &operand.ty, target, (generics, requirements), span)
    }
}

impl SwiftCodegen<'_> {
    /// `value`, of `from`, cast `as target`, where `scope`'s generics and requirements are those
    /// of the function the cast is in.
    pub(crate) fn cast_value(
        &self,
        value: SwiftExpression,
        from: &Type,
        target: &Type,
        scope: (&[Generic], &[Requirement]),
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if from == target {
            return Some(value);
        }
        let truncated = |to: IntType, value: SwiftExpression| {
            SwiftExpression::TypeName(integer(to)).call_labelled("truncatingIfNeeded", value)
        };
        let scalar = SwiftType::named("Swift", &["Unicode", "Scalar"]);
        let cast = (from, target);
        if let (Type::Int(_) | Type::Float(_), Type::Float(to)) = cast {
            return Some(SwiftExpression::TypeName(float(*to)).call(vec![value]));
        }
        let Type::Int(to) = target else {
            if let (Type::Int(IntType::U8), Type::Char) = cast {
                return Some(SwiftExpression::TypeName(scalar).call(vec![value]));
            }
            // What else `as` makes is a pointer, whose cast the driver sets aside in an island.
            self.error(
                span,
                "rydshift: a cast to a type `as` makes only of pointers",
            );
            return None;
        };
        Some(match from {
            Type::Int(_) => truncated(*to, value),
            Type::Function { .. } => {
                let (generics, requirements) = scope;
                let address = self.function_address(value, from, generics, requirements, span)?;
                truncated(*to, address)
            }
            Type::Float(from) => {
                SwiftExpression::TypeName(Runtime::Floating.ty(vec![float(*from)]))
                    .member("saturated")
                    .call(vec![value, SwiftExpression::Metatype(integer(*to))])
            }
            Type::Bool => SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(*to)]))
                .member("of")
                .call(vec![value]),
            Type::Char => truncated(*to, value.member("value")),
            // An enum of no fields is cast as its discriminant.
            Type::Adt(..) => truncated(*to, value.member(DISCRIMINANT)),
            Type::Unit
            | Type::Never
            | Type::Str
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                self.error(
                    span,
                    "rydshift: a cast of a type `as` casts only through pointers",
                );
                return None;
            }
        })
    }
}
