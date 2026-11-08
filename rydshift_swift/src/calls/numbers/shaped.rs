//! The standard library's `From` between values of one shape: an array of a tuple of its
//! elements and back, and a borrow of what an option holds of a borrow of the option.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::mutable_reference_is_object;

impl Lowering<'_, '_> {
    /// `value`, of `source`, as `target` where one is a tuple and the other an array of the
    /// tuple's parts, which move over in order. None where it is no such conversion.
    pub(super) fn reshaped(
        &self,
        value: SwiftExpression,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let ((Type::Tuple(parts), Type::Array { element, .. })
        | (Type::Array { element, .. }, Type::Tuple(parts))) = (source, target)
        else {
            return None;
        };
        if parts.is_empty() || parts.iter().any(|part| part != &**element) {
            return None;
        }
        let held = "held".to_owned();
        let read = SwiftExpression::name(&held);
        let made = if matches!(target, Type::Array { .. }) {
            SwiftExpression::Array(
                (0..parts.len())
                    .map(|position| tuple_part(read.clone(), parts.len(), position))
                    .collect(),
            )
        } else {
            let elements: Vec<SwiftExpression> = (0..parts.len())
                .map(|position| SwiftExpression::Subscript {
                    base: Box::new(read.clone()),
                    index: Box::new(SwiftExpression::Literal(Literal::Integer {
                        magnitude: u128::try_from(position).unwrap_or(u128::MAX),
                        negative: false,
                    })),
                })
                .collect();
            match <[SwiftExpression; 1]>::try_from(elements) {
                Ok([single]) => {
                    let ty = self.module.swift_type(target, Some(span));
                    match ty {
                        Some(ty) => SwiftExpression::TypeName(ty).call(vec![single]),
                        None => return Some(None),
                    }
                }
                Err(elements) => SwiftExpression::Tuple(elements),
            }
        };
        let (Some(from), Some(to)) = (
            self.module.swift_type(source, Some(span)),
            self.module.swift_type(target, Some(span)),
        ) else {
            return Some(None);
        };
        Some(Some(
            SwiftExpression::Closure {
                params: vec![(held, from)],
                throws: None,
                output: to,
                body: vec![Statement::Return(Some(made))],
            }
            .call(vec![value]),
        ))
    }

    /// A borrow of what an option holds, of `value`, a borrow `source` of the option, as the
    /// option's `as_ref` or `as_mut` makes it. None where `source` and `held` are no such pair.
    pub(super) fn borrowed_payload(
        &self,
        value: SwiftExpression,
        source: &Type,
        held: Option<&Type>,
    ) -> Option<SwiftExpression> {
        let Type::Reference { mutable, pointee } = source else {
            return None;
        };
        let Type::Std(StdType::Option, payloads) = &**pointee else {
            return None;
        };
        let Some(Type::Reference {
            mutable: lent,
            pointee: lent_payload,
        }) = held
        else {
            return None;
        };
        let payload = payloads.first()?;
        if lent != mutable || **lent_payload != *payload {
            return None;
        }
        // A shared borrow is the option; a `&mut` that is the runtime's object is the object.
        Some(if !*mutable {
            value
        } else if mutable_reference_is_object(payload) {
            value.member("value")
        } else {
            value.member("asMut").call(Vec::new())
        })
    }
}

/// The part at `position` of `tuple`, a tuple of `arity` parts: a lone part is `Tuple1`'s field.
fn tuple_part(tuple: SwiftExpression, arity: usize, position: usize) -> SwiftExpression {
    if arity == 1 {
        tuple.member("_0")
    } else {
        tuple.member(&position.to_string())
    }
}
