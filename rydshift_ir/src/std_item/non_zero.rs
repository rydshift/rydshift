//! `num::NonZero`, an integer that is never zero. A back end holds one as the integer it holds,
//! so a method of it that gives what the integer's method of the same name gives is that method
//! of the integer's (`num.rs`); these are the functions the integer has no counterpart of.

use super::StdType;
use super::num::{NumFunction, NumMethod, Numeric};
use crate::types::{IntType, Type};

/// A function of `NonZero` the integer it holds has no counterpart of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum NonZeroFunction {
    /// `NonZero::new`: the integer where it is not zero, and `None` where it is.
    New,
    /// `NonZero::get`, and the `From` and `Into` that give the integer: the integer itself.
    Get,
    /// The `TryFrom` of the integer, and its `TryInto`: the integer where it is not zero, and
    /// `TryFromIntError(Zero)` where it is.
    TryFrom,
    /// What the standard library makes without checking of an integer it has proved is not
    /// zero, or of a value made of such integers (the `Result` a conversion gives): the value
    /// itself. The resolver writes it around the integer operation an impl of `NonZero`'s is.
    Proven,
    /// `NonZero::midpoint` of the unsigned integer it names: `(lhs + rhs) / 2` rounded down,
    /// which never overflows.
    Midpoint(IntType),
    /// `NonZero::div_ceil` of the unsigned integer it names: the quotient rounded up, which is
    /// never zero and never overflows.
    DivCeil(IntType),
    /// `lhs / rhs` of the unsigned integer it names by a `NonZero` of it, which Rust divides
    /// unchecked: it never divides by zero and never overflows. The resolver writes it for the
    /// operator, and for `/=` as an assignment of it.
    Quotient(IntType),
    /// `lhs % rhs` of the same.
    Remainder(IntType),
    /// `NonZero::ilog2` of the integer it names, which never panics: it holds no zero.
    Ilog2(IntType),
    /// `NonZero::ilog10` of the same.
    Ilog10(IntType),
    /// `NonZero::from_str_radix` of the integer it names: the integer's, which panics where the
    /// integer's does on a radix outside two to 36, then `ParseIntError(Zero)` of a zero.
    FromStrRadix(IntType),
}

/// The path of `NonZero`, which names a method of an impl of one integer's alone with that
/// integer between angle brackets (`NonZero<u8>::checked_add`).
const PATH: &str = "core::num::nonzero::NonZero";

/// The methods of `NonZero` of one integer whose value is the value of the integer's method of
/// the same name, applied to what the `NonZero` holds and to its other arguments as they are.
/// `abs` among them overflows as the integer's does: by the overflow checks of the crate the
/// call is compiled in, as `#[rustc_inherit_overflow_checks]` makes it.
const INTEGER_METHODS: [NumMethod; 30] = [
    NumMethod::CheckedAdd,
    NumMethod::SaturatingAdd,
    NumMethod::CheckedMul,
    NumMethod::SaturatingMul,
    NumMethod::CheckedPow,
    NumMethod::SaturatingPow,
    NumMethod::LeadingZeros,
    NumMethod::TrailingZeros,
    NumMethod::CountOnes,
    NumMethod::IsPowerOfTwo,
    NumMethod::RotateLeft,
    NumMethod::RotateRight,
    NumMethod::SwapBytes,
    NumMethod::ReverseBits,
    NumMethod::Isqrt,
    NumMethod::CheckedNextPowerOfTwo,
    NumMethod::IsPositive,
    NumMethod::IsNegative,
    NumMethod::Abs,
    NumMethod::CheckedAbs,
    NumMethod::WrappingAbs,
    NumMethod::SaturatingAbs,
    NumMethod::OverflowingAbs,
    NumMethod::UnsignedAbs,
    NumMethod::CastSigned,
    NumMethod::CastUnsigned,
    NumMethod::CheckedNeg,
    NumMethod::WrappingNeg,
    NumMethod::SaturatingNeg,
    NumMethod::OverflowingNeg,
];

/// The function of `NonZero` at `path`: one of its own, or the method of its integer it is.
pub(super) fn parse(path: &str) -> Option<NumFunction> {
    let rest = path.strip_prefix(PATH)?;
    if let Some(name) = rest.strip_prefix("::") {
        return match name {
            "new" => Some(NumFunction::NonZero(NonZeroFunction::New)),
            "get" => Some(NumFunction::NonZero(NonZeroFunction::Get)),
            // Its caller promises the integer is not zero, which is all `Proven` assumes.
            "new_unchecked" => Some(NumFunction::NonZero(NonZeroFunction::Proven)),
            _ => None,
        };
    }
    let (held, name) = rest.strip_prefix('<')?.split_once(">::")?;
    let Numeric::Int(int) = Numeric::parse(held)? else {
        return None;
    };
    match name {
        "midpoint" => return Some(NumFunction::NonZero(NonZeroFunction::Midpoint(int))),
        "div_ceil" => return Some(NumFunction::NonZero(NonZeroFunction::DivCeil(int))),
        "ilog2" => return Some(NumFunction::NonZero(NonZeroFunction::Ilog2(int))),
        "ilog10" => return Some(NumFunction::NonZero(NonZeroFunction::Ilog10(int))),
        "from_str_radix" => return Some(NumFunction::NonZero(NonZeroFunction::FromStrRadix(int))),
        _ => {}
    }
    let method = NumMethod::parse(name).filter(|method| INTEGER_METHODS.contains(method))?;
    Some(NumFunction::Method(Numeric::Int(int), method))
}

/// The integer a `NonZero` of one holds, and nothing of any other type.
pub fn held_integer(ty: &Type) -> Option<&Type> {
    if let Type::Std(StdType::NonZero, held) = ty {
        held.first().filter(|held| matches!(held, Type::Int(_)))
    } else {
        None
    }
}

/// `ty`, or the integer it holds where it is a `NonZero`, which a back end holds as that integer.
pub fn integer_of(ty: &Type) -> &Type {
    held_integer(ty).unwrap_or(ty)
}

#[cfg(test)]
mod tests {
    use super::super::num::{NumFunction, NumMethod, Numeric};
    use super::NonZeroFunction;
    use crate::types::IntType;

    #[test]
    fn its_own_functions_are_of_every_integer() {
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero::new"),
            Some(NumFunction::NonZero(NonZeroFunction::New))
        );
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero<u16>::midpoint"),
            Some(NumFunction::NonZero(NonZeroFunction::Midpoint(
                IntType::U16
            )))
        );
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero<usize>::div_ceil"),
            Some(NumFunction::NonZero(NonZeroFunction::DivCeil(
                IntType::Usize
            )))
        );
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero<u8>::from_str_radix"),
            Some(NumFunction::NonZero(NonZeroFunction::FromStrRadix(
                IntType::U8
            )))
        );
    }

    #[test]
    fn a_method_of_one_integer_is_the_integers() {
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero<u8>::checked_add"),
            Some(NumFunction::Method(
                Numeric::Int(IntType::U8),
                NumMethod::CheckedAdd
            ))
        );
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero<i64>::leading_zeros"),
            Some(NumFunction::Method(
                Numeric::Int(IntType::I64),
                NumMethod::LeadingZeros
            ))
        );
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero<i8>::abs"),
            Some(NumFunction::Method(
                Numeric::Int(IntType::I8),
                NumMethod::Abs
            ))
        );
    }

    #[test]
    fn takes_an_unchecked_nonzero_as_proven() {
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero::new_unchecked"),
            Some(NumFunction::NonZero(NonZeroFunction::Proven))
        );
    }
}
