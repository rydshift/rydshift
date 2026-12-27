//! Numeric functions.

use super::non_zero::{self, NonZeroFunction};
use super::saturating;
use crate::types::{FloatType, IntType};

/// A numeric type.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum Numeric {
    Int(IntType),
    Float(FloatType),
}

impl Numeric {
    pub(super) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "i8" => Self::Int(IntType::I8),
            "i16" => Self::Int(IntType::I16),
            "i32" => Self::Int(IntType::I32),
            "i64" => Self::Int(IntType::I64),
            "i128" => Self::Int(IntType::I128),
            "isize" => Self::Int(IntType::Isize),
            "u8" => Self::Int(IntType::U8),
            "u16" => Self::Int(IntType::U16),
            "u32" => Self::Int(IntType::U32),
            "u64" => Self::Int(IntType::U64),
            "u128" => Self::Int(IntType::U128),
            "usize" => Self::Int(IntType::Usize),
            "f32" => Self::Float(FloatType::F32),
            "f64" => Self::Float(FloatType::F64),
            _ => return None,
        })
    }
}

named_methods! {
    /// An inherent method of a numeric type, taking and returning what Rust says it does.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum NumMethod {
        Abs = "abs",
        CheckedAbs = "checked_abs",
        WrappingAbs = "wrapping_abs",
        SaturatingAbs = "saturating_abs",
        OverflowingAbs = "overflowing_abs",
        UnsignedAbs = "unsigned_abs",
        /// `as` the signed integer of the same width, which a back end generates as the cast.
        CastSigned = "cast_signed",
        /// `as` the unsigned one.
        CastUnsigned = "cast_unsigned",
        Pow = "pow",
        CheckedAdd = "checked_add",
        CheckedSub = "checked_sub",
        CheckedMul = "checked_mul",
        CheckedDiv = "checked_div",
        CheckedRem = "checked_rem",
        CheckedDivEuclid = "checked_div_euclid",
        CheckedRemEuclid = "checked_rem_euclid",
        CheckedNeg = "checked_neg",
        CheckedShl = "checked_shl",
        CheckedShr = "checked_shr",
        CheckedPow = "checked_pow",
        WrappingAdd = "wrapping_add",
        WrappingSub = "wrapping_sub",
        WrappingMul = "wrapping_mul",
        WrappingDiv = "wrapping_div",
        WrappingRem = "wrapping_rem",
        WrappingNeg = "wrapping_neg",
        WrappingShl = "wrapping_shl",
        WrappingShr = "wrapping_shr",
        WrappingPow = "wrapping_pow",
        SaturatingAdd = "saturating_add",
        SaturatingSub = "saturating_sub",
        SaturatingMul = "saturating_mul",
        SaturatingDiv = "saturating_div",
        SaturatingNeg = "saturating_neg",
        SaturatingPow = "saturating_pow",
        OverflowingAdd = "overflowing_add",
        OverflowingSub = "overflowing_sub",
        OverflowingMul = "overflowing_mul",
        OverflowingDiv = "overflowing_div",
        OverflowingRem = "overflowing_rem",
        OverflowingNeg = "overflowing_neg",
        OverflowingShl = "overflowing_shl",
        OverflowingShr = "overflowing_shr",
        OverflowingPow = "overflowing_pow",
        CountOnes = "count_ones",
        CountZeros = "count_zeros",
        LeadingOnes = "leading_ones",
        LeadingZeros = "leading_zeros",
        TrailingOnes = "trailing_ones",
        TrailingZeros = "trailing_zeros",
        RotateLeft = "rotate_left",
        RotateRight = "rotate_right",
        SwapBytes = "swap_bytes",
        ReverseBits = "reverse_bits",
        Signum = "signum",
        IsPositive = "is_positive",
        IsNegative = "is_negative",
        RemEuclid = "rem_euclid",
        DivEuclid = "div_euclid",
        AbsDiff = "abs_diff",
        Isqrt = "isqrt",
        CheckedIsqrt = "checked_isqrt",
        Ilog = "ilog",
        Ilog2 = "ilog2",
        Ilog10 = "ilog10",
        CheckedIlog = "checked_ilog",
        CheckedIlog2 = "checked_ilog2",
        CheckedIlog10 = "checked_ilog10",
        FromStrRadix = "from_str_radix",
        ToLeBytes = "to_le_bytes",
        ToBeBytes = "to_be_bytes",
        ToNeBytes = "to_ne_bytes",
        FromLeBytes = "from_le_bytes",
        FromBeBytes = "from_be_bytes",
        FromNeBytes = "from_ne_bytes",
        ToBe = "to_be",
        ToLe = "to_le",
        FromBe = "from_be",
        FromLe = "from_le",
        IsPowerOfTwo = "is_power_of_two",
        IsMultipleOf = "is_multiple_of",
        NextPowerOfTwo = "next_power_of_two",
        CheckedNextPowerOfTwo = "checked_next_power_of_two",
        WrappingNextPowerOfTwo = "wrapping_next_power_of_two",
        Floor = "floor",
        Ceil = "ceil",
        Round = "round",
        RoundTiesEven = "round_ties_even",
        Trunc = "trunc",
        Fract = "fract",
        Sqrt = "sqrt",
        Cbrt = "cbrt",
        Powi = "powi",
        Powf = "powf",
        Exp = "exp",
        Exp2 = "exp2",
        ExpMinusOne = "exp_m1",
        Ln = "ln",
        LnOnePlus = "ln_1p",
        Log = "log",
        Log2 = "log2",
        Log10 = "log10",
        Sin = "sin",
        Cos = "cos",
        Tan = "tan",
        Asin = "asin",
        Acos = "acos",
        Atan = "atan",
        Atan2 = "atan2",
        SinCos = "sin_cos",
        Sinh = "sinh",
        Cosh = "cosh",
        Tanh = "tanh",
        Asinh = "asinh",
        Acosh = "acosh",
        Atanh = "atanh",
        Hypot = "hypot",
        Copysign = "copysign",
        AbsSub = "abs_sub",
        MulAdd = "mul_add",
        Min = "min",
        Max = "max",
        Clamp = "clamp",
        Minimum = "minimum",
        Maximum = "maximum",
        ToDegrees = "to_degrees",
        ToRadians = "to_radians",
        Recip = "recip",
        Classify = "classify",
        IsNan = "is_nan",
        IsInfinite = "is_infinite",
        IsFinite = "is_finite",
        IsNormal = "is_normal",
        IsSubnormal = "is_subnormal",
        IsSignPositive = "is_sign_positive",
        IsSignNegative = "is_sign_negative",
        TotalCmp = "total_cmp",
        ToBits = "to_bits",
        FromBits = "from_bits",
        NextUp = "next_up",
        NextDown = "next_down",
    }
}

/// The methods the standard library marks `#[rustc_inherit_overflow_checks]`, which overflow as
/// their caller's crate does, each with the method it is in a crate without overflow checks.
const INHERITS_OVERFLOW_CHECKS: [(NumMethod, NumMethod); 3] = [
    (NumMethod::Pow, NumMethod::WrappingPow),
    (NumMethod::Abs, NumMethod::WrappingAbs),
    (NumMethod::NextPowerOfTwo, NumMethod::WrappingNextPowerOfTwo),
];

impl NumMethod {
    /// The method this one is in a crate without overflow checks, where it differs.
    pub fn without_overflow_checks(self) -> Option<Self> {
        INHERITS_OVERFLOW_CHECKS
            .iter()
            .find(|(checked, _)| *checked == self)
            .map(|(_, wrapping)| *wrapping)
    }
}

named_methods! {
    /// A method of `u8` that reads the byte as ASCII.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum AsciiMethod {
        IsAscii = "is_ascii",
        IsAsciiAlphabetic = "is_ascii_alphabetic",
        IsAsciiAlphanumeric = "is_ascii_alphanumeric",
        IsAsciiControl = "is_ascii_control",
        IsAsciiDigit = "is_ascii_digit",
        IsAsciiGraphic = "is_ascii_graphic",
        IsAsciiHexdigit = "is_ascii_hexdigit",
        IsAsciiLowercase = "is_ascii_lowercase",
        IsAsciiOctdigit = "is_ascii_octdigit",
        IsAsciiPunctuation = "is_ascii_punctuation",
        IsAsciiUppercase = "is_ascii_uppercase",
        IsAsciiWhitespace = "is_ascii_whitespace",
        ToAsciiLowercase = "to_ascii_lowercase",
        ToAsciiUppercase = "to_ascii_uppercase",
        EqIgnoreAsciiCase = "eq_ignore_ascii_case",
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum NumFunction {
    Method(Numeric, NumMethod),
    Ascii(AsciiMethod),
    From,
    TryFrom,
    TryInto,
    /// A function of `NonZero`, which a back end holds as its integer.
    NonZero(NonZeroFunction),
    /// `ParseIntError::kind`: why the text was no integer, an `IntErrorKind` held by its name.
    ParseIntErrorKind,
}

impl NumFunction {
    pub fn parse(path: &str) -> Option<Self> {
        if let Some(function) = non_zero::parse(path).or_else(|| saturating::parse(path)) {
            return Some(function);
        }
        match path {
            "core::convert::From::from" => return Some(Self::From),
            "core::convert::TryFrom::try_from" => return Some(Self::TryFrom),
            "core::convert::TryInto::try_into" => return Some(Self::TryInto),
            "core::num::error::ParseIntError::kind" => return Some(Self::ParseIntErrorKind),
            _ => {}
        }
        let (owner, method) = path.strip_prefix("core::num::")?.split_once("::")?;
        let numeric = Numeric::parse(owner)?;
        if numeric == Numeric::Int(IntType::U8)
            && let Some(method) = AsciiMethod::parse(method)
        {
            return Some(Self::Ascii(method));
        }
        NumMethod::parse(method).map(|method| Self::Method(numeric, method))
    }
}

#[cfg(test)]
mod tests {
    use super::{AsciiMethod, NonZeroFunction, NumFunction, NumMethod, Numeric};
    use crate::types::{FloatType, IntType};

    #[test]
    fn parses_a_method_with_its_type() {
        assert_eq!(
            NumFunction::parse("core::num::f64::powf"),
            Some(NumFunction::Method(
                Numeric::Float(FloatType::F64),
                NumMethod::Powf
            ))
        );
        assert_eq!(
            NumFunction::parse("core::num::i32::from_str_radix"),
            Some(NumFunction::Method(
                Numeric::Int(IntType::I32),
                NumMethod::FromStrRadix
            ))
        );
        assert_eq!(NumMethod::LnOnePlus.name(), "ln_1p");
    }

    #[test]
    fn a_cast_to_the_other_sign_is_of_the_integer_or_of_its_non_zero() {
        for (path, int, method, given) in [
            (
                "core::num::u16::cast_signed",
                IntType::U16,
                NumMethod::CastSigned,
                IntType::I16,
            ),
            (
                "core::num::nonzero::NonZero<isize>::cast_unsigned",
                IntType::Isize,
                NumMethod::CastUnsigned,
                IntType::Usize,
            ),
        ] {
            assert_eq!(
                NumFunction::parse(path),
                Some(NumFunction::Method(Numeric::Int(int), method))
            );
            assert_eq!(int.of_other_sign(), given);
            assert_eq!(given.of_other_sign(), int);
        }
    }

    #[test]
    fn a_byte_classifies_as_ascii() {
        assert_eq!(
            NumFunction::parse("core::num::u8::is_ascii_digit"),
            Some(NumFunction::Ascii(AsciiMethod::IsAsciiDigit))
        );
        assert_eq!(NumFunction::parse("core::num::u16::is_ascii_digit"), None);
    }

    #[test]
    fn rejects_what_it_does_not_know() {
        assert_eq!(NumFunction::parse("core::num::f64::unknown"), None);
    }

    #[test]
    fn a_non_zero_is_parsed_before_the_integers() {
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero::get"),
            Some(NumFunction::NonZero(NonZeroFunction::Get))
        );
    }
}
