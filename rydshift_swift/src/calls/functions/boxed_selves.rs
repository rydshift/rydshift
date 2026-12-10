//! A box of `Self` a requirement of a trait of the crate's takes or gives, where `Self` is a
//! callable: the trait's protocol writes it as the runtime's `Box` of its `Value`, while the body
//! that calls the requirement holds a box of a callable as the runtime's `Owning` itself
//! (`types/written.rs`). Each crosses between the two, inside an option, a result, a vector or a
//! tuple too.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};

/// Which way a value crosses.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BoxedToward {
    /// From the protocol's form to the body's: what a requirement gives.
    Body,
    /// From the body's form to the protocol's: what a requirement takes.
    Protocol,
}

/// Whether `ty` is the trait's `Self`.
fn is_self(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(param) if param.is_self)
}

/// Whether `declared` holds a box of `Self` anywhere a crossing reaches.
fn holds_boxed_self(declared: &Type) -> bool {
    match declared {
        Type::Std(StdType::Box, parts) => parts.first().is_some_and(is_self),
        Type::Std(StdType::Option | StdType::Vec | StdType::Result, parts) | Type::Tuple(parts) => {
            parts.iter().any(holds_boxed_self)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => false,
    }
}

impl Lowering<'_, '_> {
    /// `value`, of the requirement's type `declared`, crossed `toward` a side where `self_ty`, the
    /// type `Self` is at the call, is a callable and `declared` holds a box of it. `value` itself
    /// where it holds none.
    pub(super) fn boxed_selves(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        self_ty: &Type,
        toward: BoxedToward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if self.module.callable_signature(self_ty).is_none() || !holds_boxed_self(declared) {
            return Some(value);
        }
        self.boxed_self_crossed(value, declared, self_ty, toward, span)
    }

    fn boxed_self_crossed(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        self_ty: &Type,
        toward: BoxedToward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !holds_boxed_self(declared) {
            return Some(value);
        }
        // The function a part crosses by, from the side it is on.
        let crossing = |lowering: &mut Self, part: &Type| -> Option<SwiftExpression> {
            let name = lowering.fresh("part");
            let crossed = lowering.boxed_self_crossed(
                SwiftExpression::name(&name),
                part,
                self_ty,
                toward,
                span,
            )?;
            let body_type = lowering.ty(&substituted_self(part, self_ty), span)?;
            let protocol_type = lowering.protocol_type(part, self_ty, span)?;
            let (from, to) = match toward {
                BoxedToward::Body => (protocol_type, body_type),
                BoxedToward::Protocol => (body_type, protocol_type),
            };
            Some(SwiftExpression::Closure {
                params: vec![(name, from)],
                throws: None,
                output: to,
                body: vec![Statement::Return(Some(crossed))],
            })
        };
        match declared {
            Type::Std(StdType::Box, _) => {
                let owning = self.module.is_owning(self_ty);
                Some(match (toward, owning) {
                    // The `Value` is what holds the callable, which the box holds.
                    (BoxedToward::Body, true) => value.member("value"),
                    (BoxedToward::Protocol, true) => Runtime::Box.value().call(vec![value]),
                    // The `Value` is the function itself, which the body's `Owning` calls.
                    (BoxedToward::Body, false) => Runtime::Owning.value().call_with(vec![
                        Argument {
                            label: None,
                            value: value.member("value"),
                        },
                        Argument {
                            label: Some("drop".to_owned()),
                            value: SwiftExpression::Literal(Literal::Nil),
                        },
                    ]),
                    (BoxedToward::Protocol, false) => {
                        Runtime::Box.value().call(vec![value.member("function")])
                    }
                })
            }
            Type::Std(StdType::Option, parts) => {
                let part = crossing(self, parts.first()?)?;
                Some(value.member("map").call(vec![part]))
            }
            Type::Std(StdType::Vec, parts) => {
                let part = crossing(self, parts.first()?)?;
                Some(value.member("crossed").call(vec![part]))
            }
            Type::Std(StdType::Result, parts) => {
                let mut made = value;
                if let Some(payload) = parts.first().filter(|part| holds_boxed_self(part)) {
                    let part = crossing(self, payload)?;
                    made = made.member("map").call(vec![part]);
                }
                if let Some(failure) = parts.get(1).filter(|part| holds_boxed_self(part)) {
                    let part = crossing(self, failure)?;
                    made = made.member("mapErr").call(vec![part]);
                }
                Some(made)
            }
            Type::Tuple(parts) => {
                let whole = self.fresh("whole");
                let mut made = Vec::new();
                for (index, part) in parts.iter().enumerate() {
                    let field = SwiftExpression::name(&whole).member(&index.to_string());
                    made.push(self.boxed_self_crossed(field, part, self_ty, toward, span)?);
                }
                let body_type = self.ty(&substituted_self(declared, self_ty), span)?;
                let protocol_type = self.protocol_type(declared, self_ty, span)?;
                let (from, to) = match toward {
                    BoxedToward::Body => (protocol_type, body_type),
                    BoxedToward::Protocol => (body_type, protocol_type),
                };
                Some(
                    SwiftExpression::Closure {
                        params: vec![(whole, from)],
                        throws: None,
                        output: to,
                        body: vec![Statement::Return(Some(SwiftExpression::Tuple(made)))],
                    }
                    .call(vec![value]),
                )
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => Some(value),
        }
    }

    /// `declared` as the protocol writes it at `self_ty`: each box of `Self` the runtime's `Box`
    /// of what the body holds `Self` as, everything else as the body has it.
    fn protocol_type(
        &mut self,
        declared: &Type,
        self_ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        if let Type::Std(StdType::Box, parts) = declared
            && parts.first().is_some_and(is_self)
        {
            return Some(Runtime::Box.ty(vec![self.ty(self_ty, span)?]));
        }
        let each = |lowering: &mut Self, parts: &[Type]| -> Option<Vec<SwiftType>> {
            parts
                .iter()
                .map(|part| lowering.protocol_type(part, self_ty, span))
                .collect()
        };
        match declared {
            Type::Std(StdType::Option, parts) => Some(SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: each(self, parts)?,
            }),
            Type::Std(StdType::Vec, parts) => Some(Runtime::Vec.ty(each(self, parts)?)),
            Type::Std(StdType::Result, parts) => Some(Runtime::RustResult.ty(each(self, parts)?)),
            Type::Tuple(parts) => Some(SwiftType::Tuple(each(self, parts)?)),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => self.ty(&substituted_self(declared, self_ty), span),
        }
    }
}

/// `declared` with `Self` the type it is at the call.
fn substituted_self(declared: &Type, self_ty: &Type) -> Type {
    declared.replaced(&|part| is_self(part).then(|| self_ty.clone()))
}
