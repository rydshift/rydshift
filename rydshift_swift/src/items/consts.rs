//! Const parameters, which Swift has no value generics for, are represented by generic types
//! conforming to the runtime's `ConstValue`. Calls hand their metatypes, so a function can both
//! read a constant and hand it on to a witness. Types likewise hand those metatypes to drop glue,
//! allowing a destructor to read the const arguments of the value being dropped.
//!
//! This module names the kinds and writes a scalar constant. `params` declares the kinds code is
//! generic at and reads a constant of them, `arguments` gives the kinds a call or a witness is
//! handed, `values` declares the module's enums that give a constant, and `computed` those that
//! compute one of the const parameters in scope.

use rydshift_ir::call::ConstKey;
use rydshift_ir::expression::Literal;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::types::Type;

use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal as SwiftLiteral, Type as SwiftType};
use crate::types::{integer, parameter};

mod arguments;
mod computed;
mod params;
mod values;

/// What gives the value of a const parameter the code being generated reads.
#[derive(Clone, Debug)]
pub(crate) enum HeldConst {
    /// A type parameter of the witness, the runtime's `ConstValue` that gives it, of the
    /// constant's type.
    Kind { kind: SwiftType, ty: Type },
}

/// A constant the module hands its witnesses: a scalar by its value, one built of parts or
/// computed by its key.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum HandedConst {
    Scalar(Literal),
    Keyed(ConstKey),
}

/// What tells apart the enums that give the module's constants: the constant, and the kinds of
/// the const parameters in scope it is computed of, as it is its own wherever those differ.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct ConstValueKey {
    pub(crate) constant: HandedConst,
    pub(crate) kinds: Vec<SwiftType>,
}

/// The name of the type parameter of a witness that gives its const parameter `param`.
pub(crate) fn const_kind_name(param: &GenericParamId) -> String {
    format!("Const{}", parameter(param))
}

/// The type parameter of a witness that gives its const parameter `param`.
pub(crate) fn const_kind(param: &GenericParamId) -> SwiftType {
    SwiftType::Named {
        path: vec![const_kind_name(param)],
        arguments: Vec::new(),
    }
}

/// `value`, of the scalar type `ty`, as a Swift literal of that type.
pub(crate) fn scalar_literal(value: &Literal, ty: &Type) -> Option<SwiftExpression> {
    match value {
        Literal::Bool(value) if *ty == Type::Bool => {
            Some(SwiftExpression::Literal(SwiftLiteral::Bool(*value)))
        }
        Literal::Char(character) if *ty == Type::Char => Some(SwiftExpression::Typed {
            literal: SwiftLiteral::Scalar(*character),
            ty: SwiftType::named("Swift", &["Unicode", "Scalar"]),
        }),
        Literal::Int {
            magnitude,
            negative,
        } => {
            let Type::Int(int) = ty else {
                return None;
            };
            Some(SwiftExpression::Typed {
                literal: SwiftLiteral::Integer {
                    magnitude: *magnitude,
                    negative: *negative,
                },
                ty: integer(*int),
            })
        }
        Literal::Str(text)
            if matches!(
                ty,
                Type::Reference {
                    mutable: false,
                    pointee
                } if **pointee == Type::Str
            ) =>
        {
            Some(
                Runtime::Str
                    .value()
                    .call(vec![SwiftExpression::Literal(SwiftLiteral::String(
                        text.clone(),
                    ))]),
            )
        }
        Literal::Unit
        | Literal::Bool(_)
        | Literal::Char(_)
        | Literal::Str(_)
        | Literal::Bytes(_)
        | Literal::CStr(_)
        | Literal::Float(_)
        | Literal::Std(_)
        | Literal::ConstParameter(_) => None,
    }
}
