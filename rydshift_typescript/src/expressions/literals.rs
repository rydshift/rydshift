//! Literal values.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Literal;
use rydshift_ir::std_item::constant::StdConstant;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::process::TimeConstant;
use super::super::types::{is_bigint, is_hybrid};
use super::casts::signed_number;
use crate::decisions::IntegerHolding;

const MAX_EXACT_NUMBER: u128 = 1 << 53;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn literal(&self, literal: &Literal, ty: &Type, span: SpanId) -> JsExpression<'a> {
        let js = &self.js;
        match literal {
            Literal::Unit => js.undefined(),
            Literal::Bool(value) => js.bool(*value),
            Literal::Char(character) => js.string(&character.to_string()),
            Literal::Str(text) => js.string(text),
            Literal::Bytes(bytes) => js.array(bytes.iter().map(|byte| js.number(f64::from(*byte)))),
            Literal::Float(value) => js.number(*value),
            Literal::ConstParameter(parameter) => js.ident(&self.const_parameter(parameter)),
            Literal::Std(constant) => {
                let (namespace, member) = match constant {
                    StdConstant::DurationZero => (RuntimeValue::Duration, TimeConstant::Zero),
                    StdConstant::DurationMax => (RuntimeValue::Duration, TimeConstant::Max),
                    StdConstant::DurationSecond => (RuntimeValue::Duration, TimeConstant::Second),
                    StdConstant::DurationMillisecond => {
                        (RuntimeValue::Duration, TimeConstant::Millisecond)
                    }
                    StdConstant::DurationMicrosecond => {
                        (RuntimeValue::Duration, TimeConstant::Microsecond)
                    }
                    StdConstant::DurationNanosecond => {
                        (RuntimeValue::Duration, TimeConstant::Nanosecond)
                    }
                    StdConstant::UnixEpoch => (RuntimeValue::SystemTime, TimeConstant::UnixEpoch),
                    // An exit code is the status it ends the process with.
                    StdConstant::ExitSuccess => return js.number(0.0),
                    StdConstant::ExitFailure => return js.number(1.0),
                    StdConstant::Ipv4Localhost => {
                        return self.runtime_member(RuntimeValue::Ipv4Addr, "LOCALHOST");
                    }
                    StdConstant::Ipv6Localhost => {
                        return self.runtime_member(RuntimeValue::Ipv6Addr, "LOCALHOST");
                    }
                };
                self.runtime_member(namespace, member.as_str())
            }
            Literal::Int {
                magnitude,
                negative,
            } => match ty {
                Type::Int(int) if is_bigint(*int, self.program.integers) => {
                    js.bigint(&format!("{}{magnitude}", if *negative { "-" } else { "" }))
                }
                Type::Int(int) if is_hybrid(*int, self.program.integers) => {
                    let text = format!("{}{magnitude}", if *negative { "-" } else { "" });
                    if *magnitude <= MAX_EXACT_NUMBER {
                        js.number(signed_number(*magnitude, *negative))
                    } else {
                        js.bigint(&text)
                    }
                }
                Type::Int(int) => {
                    // A program that holds every integer as a number rounds wide values.
                    let exact = *magnitude <= MAX_EXACT_NUMBER
                        || self.program.integers == IntegerHolding::Number
                        || match int {
                            IntType::I8
                            | IntType::I16
                            | IntType::I32
                            | IntType::I64
                            | IntType::I128
                            | IntType::Isize
                            | IntType::U8
                            | IntType::U16
                            | IntType::U32
                            | IntType::U64
                            | IntType::U128
                            | IntType::Usize => false,
                        };
                    if !exact {
                        self.error(
                            span,
                            "rydshift: integer literal exceeds the exact range of a JavaScript number",
                        );
                    }
                    js.number(signed_number(*magnitude, *negative))
                }
                Type::Float(_) => js.number(signed_number(*magnitude, *negative)),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Std(_, _) => {
                    self.rejected(span, "rydshift: integer literal of a non-numeric type")
                }
            },
        }
    }
}
