//! The numeric types' methods, and the conversions between primitives that `From` and
//! `TryFrom` make.

use convert_case::{Case, Casing};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::non_zero::{held_integer, integer_of};
use rydshift_ir::std_item::num::{NumFunction, NumMethod, Numeric};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::{float, integer};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn num_call(
        &mut self,
        function: NumFunction,
        layouts: Option<LayoutSite>,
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
                let value = self.one(arguments, span, out)?;
                self.converted(value, source, output, layouts, span)
            }
            NumFunction::NonZero(function) => {
                self.non_zero_call(function, arguments, output, span, out)
            }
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

    /// `value`, of `source`, as `target` by the standard library's `From`: a `String` of text or
    /// of a `char`, a `Vec` of an array, which grows by the layout `layouts` hands on, or of a
    /// deque or a heap, whose buffer it takes, or a primitive of another, which never loses a
    /// value.
    pub(crate) fn converted(
        &self,
        value: SwiftExpression,
        source: &Type,
        target: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let pair = (source.peel_references(), target.peel_references());
        // A `NonZero` is the integer it holds, and each `From` of or to one the integers'.
        if held_integer(pair.0).is_some() || held_integer(pair.1).is_some() {
            return self.converted(value, integer_of(pair.0), integer_of(pair.1), layouts, span);
        }
        if let (Type::Str | Type::Std(StdType::String, _), Type::Std(StdType::String, _)) = pair {
            return Some(self.owned_text(value, Some(source)));
        }
        if let (Type::Std(StdType::IoErrorKind, _), Type::Std(StdType::IoError, _)) = pair {
            return Some(
                Runtime::IoError
                    .value()
                    .member("fromKind")
                    .call(vec![value]),
            );
        }
        if let (Type::Int(_) | Type::Float(_), Type::Int(_) | Type::Float(_))
        | (Type::Int(IntType::U8), Type::Char) = pair
        {
            let ty = self.module.swift_type(target, Some(span))?;
            return Some(SwiftExpression::TypeName(ty).call(vec![value]));
        }
        // An array's elements move into the vector, and a `char` is written as its UTF-8.
        if let (Type::Array { .. }, Type::Std(StdType::Vec, _)) = (source, target) {
            let ty = self.module.swift_type(target, Some(span))?;
            let growth = self.vec_growth(layouts, span)?;
            return Some(SwiftExpression::TypeName(ty).call_with(vec![
                Argument {
                    label: Some("elements".to_owned()),
                    value,
                },
                Argument {
                    label: Some("growth".to_owned()),
                    value: growth,
                },
            ]));
        }
        // A deque's and a heap's buffer become the vector's, the deque's elements made contiguous.
        if let (Type::Std(StdType::VecDeque | StdType::BinaryHeap, _), Type::Std(StdType::Vec, _)) =
            (source, target)
        {
            return Some(value.member("intoVec").call(Vec::new()));
        }
        if let (Type::Char, Type::Std(StdType::String, _)) = (source, target) {
            return Some(Runtime::RustString.value().call_labelled("char", value));
        }
        if let (Type::Bool, Type::Int(int)) = pair {
            return Some(
                SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(*int)]))
                    .member("of")
                    .call(vec![value]),
            );
        }
        if let (Type::Char, Type::Int(int)) = pair {
            return Some(
                SwiftExpression::TypeName(integer(*int)).call(vec![value.member("value")]),
            );
        }
        if let (Type::Int(IntType::U8), Type::Std(StdType::ExitCode, _)) = pair {
            let ty = self.module.swift_type(target, Some(span))?;
            return Some(
                SwiftExpression::TypeName(ty)
                    .member("from")
                    .call(vec![value]),
            );
        }
        if let Type::Std(StdType::Cow, _) = target
            && let Some((case, held)) = cow_of(source, value)
        {
            let ty = self.module.swift_type(target, Some(span))?;
            return Some(SwiftExpression::TypeName(ty).member(case).call(vec![held]));
        }
        self.module
            .unsupported(Some(span), "this conversion of the standard library's")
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
            return self.module.unsupported(
                Some(span),
                "this fallible conversion of the standard library's",
            );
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
        let parser = match target {
            Some(Type::Int(int)) => Runtime::Integer.ty(vec![integer(*int)]),
            Some(Type::Float(float_type)) => Runtime::Floating.ty(vec![float(*float_type)]),
            Some(Type::Bool) => Runtime::Boolean.ty(Vec::new()),
            Some(Type::Char) => Runtime::Char.ty(Vec::new()),
            Some(Type::Std(StdType::String, _)) => Runtime::RustString.ty(Vec::new()),
            Some(
                Type::Unit
                | Type::Never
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
                | Type::Std(..),
            )
            | None => {
                return self
                    .module
                    .unsupported(Some(span), "parsing text as this type");
            }
        };
        Some(
            SwiftExpression::TypeName(parser)
                .member("fromStr")
                .call(vec![text]),
        )
    }
}

/// The variant of a `Cow` of a slice that `From` makes of `value`, of `source`, and what it holds:
/// a borrow of a slice, of an array or of a vector borrows its elements, and a vector is owned.
fn cow_of(source: &Type, value: SwiftExpression) -> Option<(&'static str, SwiftExpression)> {
    match source {
        Type::Std(StdType::Vec, _) => Some(("Owned", value)),
        Type::Reference {
            mutable: false,
            pointee,
        } => match pointee.as_ref() {
            Type::Slice(_) => Some(("Borrowed", value)),
            Type::Array { .. } => Some(("Borrowed", SwiftExpression::Whole(Box::new(value)))),
            Type::Std(StdType::Vec, _) => Some((
                "Borrowed",
                SwiftExpression::Whole(Box::new(value.member("elements"))),
            )),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => None,
        },
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => None,
    }
}

/// The runtime's name for the standard library's method `name`.
fn member_name(name: &str) -> String {
    name.from_case(Case::Snake).to_case(Case::Camel)
}

/// Whether the runtime's form of `method` of `numeric` may panic, as the standard library's
/// does: on a zero divisor, an argument out of its domain, or an overflow the crate checks.
fn throws(numeric: Numeric, method: NumMethod) -> bool {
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
        | NumMethod::MulAdd
        | NumMethod::Min
        | NumMethod::Max
        | NumMethod::Minimum
        | NumMethod::Maximum
        | NumMethod::ToDegrees
        | NumMethod::ToRadians
        | NumMethod::Recip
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
