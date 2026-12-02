//! Rust's literals as Swift writes them, each of the type Rust gave it.

use rydshift_ir::expression::Literal;
use rydshift_ir::std_item::constant::StdConstant;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{FloatType, IntType, Type};

use super::Lowering;
use crate::items::consts::scalar_literal;
use crate::runtime::{CText, Concurrency, Runtime};
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal as SwiftLiteral, Type as SwiftType,
};
use crate::types;

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn literal(
        &mut self,
        literal: &Literal,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match literal {
            Literal::Unit => Some(SwiftExpression::Tuple(Vec::new())),
            Literal::Bool(_) | Literal::Char(_) | Literal::Int { .. } => {
                match scalar_literal(literal, ty) {
                    Some(scalar) => Some(scalar),
                    None => {
                        self.module.error(
                            span,
                            "rydshift: a scalar literal reached Swift lowering with a mismatched type",
                        );
                        None
                    }
                }
            }
            Literal::Str(text) => Some(Runtime::Str.value().call(vec![SwiftExpression::Literal(
                SwiftLiteral::String(text.clone()),
            )])),
            Literal::Float(value) => {
                let Type::Float(float) = ty else {
                    self.module.error(
                        span,
                        "rydshift: a float literal reached Swift lowering with a non-float type",
                    );
                    return None;
                };
                Some(float_literal(*value, *float))
            }
            // A byte string is a borrow of an array, which is the array.
            Literal::Bytes(bytes) => Some(SwiftExpression::Array(
                bytes
                    .iter()
                    .map(|byte| SwiftExpression::Typed {
                        literal: SwiftLiteral::Integer {
                            magnitude: u128::from(*byte),
                            negative: false,
                        },
                        ty: types::integer(IntType::U8),
                    })
                    .collect(),
            )),
            // A C string is the runtime's vector of its bytes, its nul last.
            Literal::CStr(bytes) => Some(CText::CStrs.value().member("literal").call(
                vec![SwiftExpression::Array(
                    bytes
                        .iter()
                        .map(|byte| SwiftExpression::Typed {
                            literal: SwiftLiteral::Integer {
                                magnitude: u128::from(*byte),
                                negative: false,
                            },
                            ty: types::integer(IntType::U8),
                        })
                        .collect(),
                )],
            )),
            Literal::Std(constant) => Some(std_constant(*constant)),
            Literal::ConstParameter(id) => self.module.const_value(id, span),
        }
    }
}

/// A float of `value`, exactly. A finite one is the shortest decimal that reads back as it,
/// which is how Rust's `Debug` writes it and which Swift reads exactly as Rust does; a zero's
/// sign, an infinity and a NaN are each written as the type's own.
fn float_literal(value: f64, float: FloatType) -> SwiftExpression {
    let ty = types::float(float);
    let negated = |operand: SwiftExpression, negative: bool| {
        if negative {
            SwiftExpression::Prefix {
                operator: "-",
                operand: Box::new(operand),
            }
        } else {
            operand
        }
    };
    // Swift warns of a subnormal literal: an `f64` one is its bits, and an `f32` one the
    // `Double` it is exactly, which is normal.
    let subnormal = match float {
        FloatType::F64 => value.is_subnormal(),
        FloatType::F32 => value != 0.0 && value.abs() < f64::from(f32::MIN_POSITIVE),
    };
    if subnormal {
        return match float {
            FloatType::F64 => bits(ty, value),
            FloatType::F32 => SwiftExpression::TypeName(ty).call(vec![SwiftExpression::Typed {
                literal: SwiftLiteral::Float(format!("{value:?}")),
                ty: types::float(FloatType::F64),
            }]),
        };
    }
    if value.is_finite() && value != 0.0 {
        let text = match float {
            FloatType::F64 => Some(format!("{value:?}")),
            FloatType::F32 => single_text(value),
        };
        return match text {
            Some(text) => SwiftExpression::Typed {
                literal: SwiftLiteral::Float(text),
                ty,
            },
            // The `Double` an `f32` is exactly, which Swift narrows without rounding.
            None => SwiftExpression::TypeName(ty).call(vec![SwiftExpression::Typed {
                literal: SwiftLiteral::Float(format!("{value:?}")),
                ty: types::float(FloatType::F64),
            }]),
        };
    }
    let negative = value.is_sign_negative();
    if value == 0.0 {
        return negated(
            SwiftExpression::Typed {
                literal: SwiftLiteral::Float("0.0".to_owned()),
                ty,
            },
            negative,
        );
    }
    if value.is_infinite() {
        return negated(SwiftExpression::TypeName(ty).member("infinity"), negative);
    }
    match float {
        // A NaN of `f64` keeps every bit of it.
        FloatType::F64 => bits(ty, value),
        // A NaN literal of `f32` is Rust's own NaN, which is Swift's, with its sign.
        FloatType::F32 => negated(SwiftExpression::TypeName(ty).member("nan"), negative),
    }
}

/// The shortest decimal of the `f32` that `value` holds exactly, as Rust's `Debug` writes it: an
/// `f32`'s own digits, which an `f64`'s can fall outside of. The `f64`'s digits read as an `f32`
/// give it back, which the comparison confirms; there is none for a value that is no `f32`.
fn single_text(value: f64) -> Option<String> {
    let single: f32 = format!("{value:?}").parse().ok()?;
    (f64::from(single) == value).then(|| format!("{single:?}"))
}

/// The `f64` `value`, of the Swift type `ty`, by its bits.
fn bits(ty: SwiftType, value: f64) -> SwiftExpression {
    SwiftExpression::Call {
        callee: Box::new(SwiftExpression::TypeName(ty)),
        arguments: vec![Argument {
            label: Some("bitPattern".to_owned()),
            value: SwiftExpression::Typed {
                literal: SwiftLiteral::Integer {
                    magnitude: u128::from(value.to_bits()),
                    negative: false,
                },
                ty: SwiftType::named("Swift", &["UInt64"]),
            },
        }],
    }
}

/// A constant of the standard library: a static of the runtime's type it is a value of.
fn std_constant(constant: StdConstant) -> SwiftExpression {
    let (runtime, name) = match constant {
        // Each use of the constant is a `Once` of its own, as a `const`'s is.
        StdConstant::OnceInit => {
            return Runtime::Concurrency(Concurrency::Once)
                .value()
                .call(Vec::new());
        }
        StdConstant::DurationZero => (Runtime::RustDuration, "ZERO"),
        StdConstant::DurationMax => (Runtime::RustDuration, "MAX"),
        StdConstant::DurationSecond => (Runtime::RustDuration, "SECOND"),
        StdConstant::DurationMillisecond => (Runtime::RustDuration, "MILLISECOND"),
        StdConstant::DurationMicrosecond => (Runtime::RustDuration, "MICROSECOND"),
        StdConstant::DurationNanosecond => (Runtime::RustDuration, "NANOSECOND"),
        StdConstant::UnixEpoch => (Runtime::SystemTime, "UNIX_EPOCH"),
        StdConstant::ExitSuccess => (Runtime::ExitCode, "SUCCESS"),
        StdConstant::ExitFailure => (Runtime::ExitCode, "FAILURE"),
        StdConstant::Ipv4Localhost => (Runtime::Ipv4Addr, "LOCALHOST"),
        StdConstant::Ipv4Unspecified => (Runtime::Ipv4Addr, "UNSPECIFIED"),
        StdConstant::Ipv4Broadcast => (Runtime::Ipv4Addr, "BROADCAST"),
        StdConstant::Ipv6Localhost => (Runtime::Ipv6Addr, "LOCALHOST"),
        StdConstant::Ipv6Unspecified => (Runtime::Ipv6Addr, "UNSPECIFIED"),
    };
    runtime.value().member(name)
}
