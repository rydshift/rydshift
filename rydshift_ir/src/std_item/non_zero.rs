//! `num::NonZero`, an integer that is never zero. A back end holds one as the integer it holds,
//! so a method of it that gives what the integer's method of the same name gives is that method
//! of the integer's (`num.rs`); these are the functions the integer has no counterpart of.

use super::num::{NumFunction, NumMethod, Numeric};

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
}

/// The path of `NonZero`, which names a method of an impl of one integer's alone with that
/// integer between angle brackets (`NonZero<u8>::checked_add`).
const PATH: &str = "core::num::nonzero::NonZero";

/// The methods of `NonZero` of one integer whose value is the value of the integer's method of
/// the same name, applied to what the `NonZero` holds and to its other arguments as they are.
const INTEGER_METHODS: [NumMethod; 29] = [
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
    NumMethod::Ilog2,
    NumMethod::Ilog10,
    NumMethod::Isqrt,
    NumMethod::CheckedNextPowerOfTwo,
    NumMethod::IsPositive,
    NumMethod::IsNegative,
    NumMethod::CheckedAbs,
    NumMethod::WrappingAbs,
    NumMethod::SaturatingAbs,
    NumMethod::OverflowingAbs,
    NumMethod::UnsignedAbs,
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
            _ => None,
        };
    }
    let (held, name) = rest.strip_prefix('<')?.split_once(">::")?;
    let Numeric::Int(int) = Numeric::parse(held)? else {
        return None;
    };
    let method = NumMethod::parse(name).filter(|method| INTEGER_METHODS.contains(method))?;
    Some(NumFunction::Method(Numeric::Int(int), method))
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
    }

    #[test]
    fn rejects_what_is_not_the_integers() {
        // `new_unchecked` is unsafe, and `abs` wraps inside the library where the integer's
        // takes the caller's overflow checks.
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero::new_unchecked"),
            None
        );
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero<i8>::abs"),
            None
        );
        assert_eq!(
            NumFunction::parse("core::num::nonzero::NonZero<u8>::midpoint"),
            None
        );
    }
}
