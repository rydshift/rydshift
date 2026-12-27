//! Literal values.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Literal;
use rydshift_ir::std_item::constant::StdConstant;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::process::TimeConstant;
use super::super::types::{is_bigint, is_hybrid};
use super::numeric::signed_number;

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
            // A C string is its bytes, the nul last.
            Literal::CStr(bytes) => js.call(
                self.runtime_member(RuntimeValue::CStr, "literal"),
                [js.array(bytes.iter().map(|byte| js.number(f64::from(*byte))))],
            ),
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
                    // Each use of the constant is a `Once` of its own, as a `const`'s is.
                    StdConstant::OnceInit => {
                        return js.call(self.runtime_member(RuntimeValue::Once, "new"), []);
                    }
                    // An exit code is the status it ends the process with.
                    StdConstant::ExitSuccess => return js.number(0.0),
                    StdConstant::ExitFailure => return js.number(1.0),
                    StdConstant::Ipv4Localhost => {
                        return self.runtime_member(RuntimeValue::Ipv4Addr, "LOCALHOST");
                    }
                    StdConstant::Ipv4Unspecified => {
                        return self.runtime_member(RuntimeValue::Ipv4Addr, "UNSPECIFIED");
                    }
                    StdConstant::Ipv4Broadcast => {
                        return self.runtime_member(RuntimeValue::Ipv4Addr, "BROADCAST");
                    }
                    StdConstant::Ipv6Localhost => {
                        return self.runtime_member(RuntimeValue::Ipv6Addr, "LOCALHOST");
                    }
                    StdConstant::Ipv6Unspecified => {
                        return self.runtime_member(RuntimeValue::Ipv6Addr, "UNSPECIFIED");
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
                // In exact holding, wide integers took the bigint branch and pointer-sized
                // integers took the hybrid branch. Every remaining Rust integer fits exactly in
                // a JavaScript number. Number holding explicitly permits rounding wide values.
                Type::Int(_) => js.number(signed_number(*magnitude, *negative)),
                Type::Float(_) => js.number(signed_number(*magnitude, *negative)),
                Type::Unit
                | Type::RawPointer { .. }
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
