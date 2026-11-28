//! The field of an `AssertUnwindSafe`, read as the type it holds, and its place.

use super::erased_assertion;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::runtime::owning::owning_of;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

impl SwiftCodegen<'_> {
    /// The field of `value`, an `AssertUnwindSafe` of `ty`, read as its Rust held type.
    pub(crate) fn asserted_field(&self, value: SwiftExpression, ty: &Type) -> SwiftExpression {
        if let Type::Std(StdType::AssertUnwindSafe, arguments) = ty.peel_references()
            && let Some(held) = arguments.first()
            && erased_assertion(ty.peel_references())
        {
            if self.is_owning(held) {
                value
            } else if super::is_pointer(held) {
                crate::runtime::owning::pointer_of_owning(&value)
            } else {
                value.member("function")
            }
        } else {
            value.member("_0")
        }
    }

    /// The field of `value`, a mutable place of an `AssertUnwindSafe` of `ty`.
    pub(crate) fn asserted_field_place(
        &self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::Std(StdType::AssertUnwindSafe, arguments) = ty.peel_references() else {
            self.error(
                span,
                "rydshift: an asserted field read of what is no `AssertUnwindSafe`",
            );
            return None;
        };
        let Some(held) = arguments.first() else {
            self.error(span, "rydshift: an `AssertUnwindSafe` of no type");
            return None;
        };
        if !erased_assertion(ty.peel_references()) {
            return Some(
                Runtime::AssertUnwindSafe
                    .value()
                    .member("lent")
                    .call(vec![value]),
            );
        }
        if self.is_owning(held) {
            return Some(value);
        }
        let held_type = self.swift_type(held, Some(span))?;
        let written = "written".to_owned();
        Some(Runtime::MutRef.value().call_with(vec![
            Argument {
                label: Some("get".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: held_type.clone(),
                    body: vec![Statement::Return(Some(if super::is_pointer(held) {
                        crate::runtime::owning::pointer_of_owning(&value.clone().member("value"))
                    } else {
                        value.clone().member("value").member("function")
                    }))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![(written.clone(), held_type)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: vec![Statement::Assign {
                        target: value.member("value"),
                        value: if super::is_pointer(held) {
                            crate::runtime::owning::owning_of_pointer(SwiftExpression::Name(
                                written,
                            ))
                        } else {
                            owning_of(SwiftExpression::Name(written))
                        },
                    }],
                },
            },
        ]))
    }
}

/// An `AssertUnwindSafe` of `ty` made of `values`, where it is of a function pointer: the `Owning`
/// of its function, at its address.
pub(crate) fn asserted_pointer(ty: &Type, values: &[SwiftExpression]) -> Option<SwiftExpression> {
    let Type::Std(StdType::AssertUnwindSafe, held) = ty else {
        return None;
    };
    if !held.first().is_some_and(super::is_pointer) {
        return None;
    }
    Some(crate::runtime::owning::owning_of_pointer(
        values.first()?.clone(),
    ))
}
