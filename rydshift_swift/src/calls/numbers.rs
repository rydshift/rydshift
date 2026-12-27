//! The numeric types' methods, and the conversions between primitives that `From` and
//! `TryFrom` make.

use convert_case::{Case, Casing};
use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::non_zero::held_integer;
use rydshift_ir::std_item::num::{NumFunction, NumMethod, Numeric};
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::calls::net::net_runtime_of;
use crate::runtime::{CText, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{float, integer};

mod cloned;
mod converted;
mod held;
mod shaped;

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn num_call(
        &mut self,
        function: NumFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match function {
            NumFunction::Method(numeric, method) => {
                // These inherit the crate's overflow checks: without them, they wrap.
                let method = match numeric {
                    Numeric::Int(_) if !self.overflow().checks() => {
                        method.without_overflow_checks().unwrap_or(method)
                    }
                    Numeric::Int(_) | Numeric::Float(_) => method,
                };
                let values = self.operands(arguments.iter(), out)?;
                if let (Numeric::Int(int), NumMethod::CastSigned | NumMethod::CastUnsigned) =
                    (numeric, method)
                {
                    let (from, to) = (Type::Int(int), Type::Int(int.of_other_sign()));
                    let value = values.into_iter().next()?;
                    return self
                        .module
                        .cast_value(value, &from, &to, self.code_scope(), span);
                }
                let namespace = match numeric {
                    Numeric::Int(int) => Runtime::Integer.ty(vec![integer(int)]),
                    Numeric::Float(float_type) => Runtime::Floating.ty(vec![float(float_type)]),
                };
                let called = SwiftExpression::TypeName(namespace)
                    .member(&member_name(method.name()))
                    .call(values);
                Some(if throws(numeric, method) {
                    called.tried()
                } else {
                    called
                })
            }
            NumFunction::Ascii(method) => {
                let values = self.operands(arguments.iter(), out)?;
                Some(
                    SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(IntType::U8)]))
                        .member(&member_name(method.name()))
                        .call(values),
                )
            }
            NumFunction::From => {
                let source = arguments.first().map(|argument| &argument.ty)?;
                if let [argument] = arguments
                    && let Some(made) = self.cow_of_place(argument, output, span, out)
                {
                    return made;
                }
                let value = self.one(arguments, span, out)?;
                self.converted(value, source, output, &call.proofs, call.layouts, span)
            }
            NumFunction::NonZero(function) => {
                self.non_zero_call(function, arguments, output, span, out)
            }
            NumFunction::ParseIntErrorKind => self.runtime_call(
                Called::Made(Runtime::ParseIntError, "kindOf"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            NumFunction::TryFrom | NumFunction::TryInto => {
                let source = arguments.first().map(|argument| &argument.ty)?;
                let value = self.one(arguments, span, out)?;
                let Type::Std(StdType::Result, parts) = output.peel_references() else {
                    self.module.error(
                        span,
                        "rydshift: a fallible conversion that gives no `Result`",
                    );
                    return None;
                };
                let target = parts.first()?;
                self.try_converted(value, source, target, span)
            }
        }
    }

    /// `value`, of `source`, as `target` by the standard library's `TryFrom`: a `Result` of the
    /// value where it fits, and of the error the conversion reports where it does not.
    pub(crate) fn try_converted(
        &self,
        value: SwiftExpression,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // An array of a slice, a vector or a boxed slice checks its length as the witness of its
        // `TryFrom` does.
        if let Some(array) = self.module.array_try_from(source, target, span) {
            return Some(
                SwiftExpression::TypeName(array?)
                    .member("tryFrom")
                    .call(vec![value])
                    .tried(),
            );
        }
        // A `String` of a `CString` is its `into_string`.
        if matches!(source, Type::Std(StdType::CStr(CStrType::CString), _)) {
            return Some(CText::CStrs.value().member("intoString").call(vec![value]));
        }
        let pair = (source.peel_references(), target.peel_references());
        // A `NonZero` is made of its integer where it is not zero, and of a `NonZero` of another
        // as the integers convert, since a value that converts is the same value.
        if let Some(held @ Type::Int(int)) = held_integer(pair.1)
            && pair.0 == held
        {
            return Some(
                SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(*int)]))
                    .member("nonZeroTryFrom")
                    .call(vec![value]),
            );
        }
        if let (Some(from), Some(to)) = (held_integer(pair.0), held_integer(pair.1)) {
            return self.try_converted(value, from, to, span);
        }
        let namespace = if let (Type::Int(_), Type::Int(int)) = pair {
            Runtime::Integer.ty(vec![integer(*int)])
        } else if let (Type::Char, Type::Int(int)) = pair {
            Runtime::Integer.ty(vec![integer(*int)])
        } else if let (Type::Int(IntType::U32), Type::Char) = pair {
            Runtime::Char.ty(Vec::new())
        } else {
            self.module.error(
                span,
                "rydshift: a resolved numeric `TryFrom` has operands outside the integer, character and `NonZero` implementations",
            );
            return None;
        };
        Some(
            SwiftExpression::TypeName(namespace)
                .member("tryFrom")
                .call(vec![value]),
        )
    }
}

impl Lowering<'_, '_> {
    /// `text`, a `str`, read as `target` by its `FromStr`, where it is an integer, a float, a
    /// `bool` or a `char`: a `Result` of the value or of why the text is none.
    pub(crate) fn parsed(
        &self,
        text: SwiftExpression,
        target: Option<&Type>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // A `NonZero` is parsed as its integer is, and refuses a zero.
        if let Some(Type::Int(int)) = target.and_then(held_integer) {
            return Some(
                SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(*int)]))
                    .member("nonZeroFromStr")
                    .call(vec![text]),
            );
        }
        // A stream and a literal are lexed by the bridge, which a program has none of.
        if let Some(Type::Std(
            StdType::ProcMacro(held @ (ProcMacroType::TokenStream | ProcMacroType::Literal)),
            _,
        )) = target
        {
            let value = if *held == ProcMacroType::TokenStream {
                Runtime::TokenStream.ty(Vec::new())
            } else {
                SwiftType::named("Swift", &["Never"])
            };
            return Some(
                SwiftExpression::TypeName(
                    Runtime::ProcMacro
                        .ty(Vec::new())
                        .member("FromStr", vec![value]),
                )
                .member("fromStr")
                .call(vec![text])
                .tried(),
            );
        }
        let parser = match target {
            Some(Type::Int(int)) => Runtime::Integer.ty(vec![integer(*int)]),
            Some(Type::Float(float_type)) => Runtime::Floating.ty(vec![float(*float_type)]),
            Some(Type::Bool) => Runtime::Boolean.ty(Vec::new()),
            Some(Type::Char) => Runtime::Char.ty(Vec::new()),
            // Where the crate reads where text lies, the string is a copy of its own.
            Some(Type::Std(StdType::String, _)) if self.module.places_viewed_text() => {
                return Some(
                    SwiftExpression::TypeName(Runtime::RustString.ty(Vec::new()))
                        .member("placedFromStr")
                        .call(vec![text]),
                );
            }
            Some(Type::Std(StdType::String, _)) => Runtime::RustString.ty(Vec::new()),
            Some(Type::Std(StdType::CStr(CStrType::CString), _)) => CText::CStrs.ty(Vec::new()),
            Some(Type::Std(standard, _)) if let Some(address) = net_runtime_of(*standard) => {
                address.ty(Vec::new())
            }
            Some(
                Type::Unit
                | Type::Never
                | Type::Str
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Std(..),
            )
            | None => {
                self.module.error(
                    span,
                    "rydshift: a standard `FromStr` call has an unmapped output type",
                );
                return None;
            }
        };
        Some(
            SwiftExpression::TypeName(parser)
                .member("fromStr")
                .call(vec![text]),
        )
    }
}

/// The runtime's name for the standard library's method `name`.
fn member_name(name: &str) -> String {
    name.from_case(Case::Snake).to_case(Case::Camel)
}

/// Whether the runtime's form of `method` of `numeric` may panic, as the standard library's
/// does: on a zero divisor, an argument out of its domain, or an overflow the crate checks.
/// Whether the runtime's implementation of `method` on `numeric` throws.
pub(crate) fn throws(numeric: Numeric, method: NumMethod) -> bool {
    let integral = matches!(numeric, Numeric::Int(_));
    match method {
        NumMethod::Abs | NumMethod::DivEuclid | NumMethod::RemEuclid => integral,
        NumMethod::Isqrt => matches!(numeric, Numeric::Int(width) if width.is_signed()),
        NumMethod::Pow
        | NumMethod::NextPowerOfTwo
        | NumMethod::WrappingDiv
        | NumMethod::WrappingRem
        | NumMethod::SaturatingDiv
        | NumMethod::OverflowingDiv
        | NumMethod::OverflowingRem
        | NumMethod::Ilog
        | NumMethod::Ilog2
        | NumMethod::Ilog10
        | NumMethod::FromStrRadix
        | NumMethod::Clamp => true,
        NumMethod::CheckedAbs
        | NumMethod::WrappingAbs
        | NumMethod::SaturatingAbs
        | NumMethod::OverflowingAbs
        | NumMethod::UnsignedAbs
        | NumMethod::CastSigned
        | NumMethod::CastUnsigned
        | NumMethod::CheckedAdd
        | NumMethod::CheckedSub
        | NumMethod::CheckedMul
        | NumMethod::CheckedDiv
        | NumMethod::CheckedRem
        | NumMethod::CheckedDivEuclid
        | NumMethod::CheckedRemEuclid
        | NumMethod::CheckedNeg
        | NumMethod::CheckedShl
        | NumMethod::CheckedShr
        | NumMethod::CheckedPow
        | NumMethod::WrappingAdd
        | NumMethod::WrappingSub
        | NumMethod::WrappingMul
        | NumMethod::WrappingNeg
        | NumMethod::WrappingShl
        | NumMethod::WrappingShr
        | NumMethod::WrappingPow
        | NumMethod::SaturatingAdd
        | NumMethod::SaturatingSub
        | NumMethod::SaturatingMul
        | NumMethod::SaturatingNeg
        | NumMethod::SaturatingPow
        | NumMethod::OverflowingAdd
        | NumMethod::OverflowingSub
        | NumMethod::OverflowingMul
        | NumMethod::OverflowingNeg
        | NumMethod::OverflowingShl
        | NumMethod::OverflowingShr
        | NumMethod::OverflowingPow
        | NumMethod::CountOnes
        | NumMethod::CountZeros
        | NumMethod::LeadingOnes
        | NumMethod::LeadingZeros
        | NumMethod::TrailingOnes
        | NumMethod::TrailingZeros
        | NumMethod::RotateLeft
        | NumMethod::RotateRight
        | NumMethod::SwapBytes
        | NumMethod::ReverseBits
        | NumMethod::Signum
        | NumMethod::IsPositive
        | NumMethod::IsNegative
        | NumMethod::AbsDiff
        | NumMethod::CheckedIsqrt
        | NumMethod::CheckedIlog
        | NumMethod::CheckedIlog2
        | NumMethod::CheckedIlog10
        | NumMethod::ToLeBytes
        | NumMethod::ToBeBytes
        | NumMethod::ToNeBytes
        | NumMethod::FromLeBytes
        | NumMethod::FromBeBytes
        | NumMethod::FromNeBytes
        | NumMethod::ToBe
        | NumMethod::ToLe
        | NumMethod::FromBe
        | NumMethod::FromLe
        | NumMethod::IsPowerOfTwo
        | NumMethod::IsMultipleOf
        | NumMethod::CheckedNextPowerOfTwo
        | NumMethod::WrappingNextPowerOfTwo
        | NumMethod::Floor
        | NumMethod::Ceil
        | NumMethod::Round
        | NumMethod::RoundTiesEven
        | NumMethod::Trunc
        | NumMethod::Fract
        | NumMethod::Sqrt
        | NumMethod::Cbrt
        | NumMethod::Powi
        | NumMethod::Powf
        | NumMethod::Exp
        | NumMethod::Exp2
        | NumMethod::ExpMinusOne
        | NumMethod::Ln
        | NumMethod::LnOnePlus
        | NumMethod::Log
        | NumMethod::Log2
        | NumMethod::Log10
        | NumMethod::Sin
        | NumMethod::Cos
        | NumMethod::Tan
        | NumMethod::Asin
        | NumMethod::Acos
        | NumMethod::Atan
        | NumMethod::Atan2
        | NumMethod::SinCos
        | NumMethod::Sinh
        | NumMethod::Cosh
        | NumMethod::Tanh
        | NumMethod::Asinh
        | NumMethod::Acosh
        | NumMethod::Atanh
        | NumMethod::Hypot
        | NumMethod::Copysign
        | NumMethod::AbsSub
        | NumMethod::MulAdd
        | NumMethod::Min
        | NumMethod::Max
        | NumMethod::Minimum
        | NumMethod::Maximum
        | NumMethod::ToDegrees
        | NumMethod::ToRadians
        | NumMethod::Recip
        | NumMethod::Classify
        | NumMethod::IsNan
        | NumMethod::IsInfinite
        | NumMethod::IsFinite
        | NumMethod::IsNormal
        | NumMethod::IsSubnormal
        | NumMethod::IsSignPositive
        | NumMethod::IsSignNegative
        | NumMethod::TotalCmp
        | NumMethod::ToBits
        | NumMethod::FromBits
        | NumMethod::NextUp
        | NumMethod::NextDown => false,
    }
}

#[cfg(test)]
mod tests {
    use super::member_name;

    #[test]
    fn names_a_method_as_the_runtime_does() {
        assert_eq!(member_name("checked_add"), "checkedAdd");
        assert_eq!(member_name("ln_1p"), "ln1p");
        assert_eq!(member_name("exp_m1"), "expM1");
        assert_eq!(member_name("sqrt"), "sqrt");
        assert_eq!(member_name("is_ascii_hexdigit"), "isAsciiHexdigit");
    }
}
