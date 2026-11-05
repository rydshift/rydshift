//! `num::Saturating`'s own methods, which a back end holds as the integer it holds: each is the
//! integer's method its impl calls, applied to what the `Saturating` holds and to its other
//! arguments as they are.

use super::num::{NumFunction, NumMethod, Numeric};

/// The path of `Saturating`, which names a method of an impl of one integer's alone with that
/// integer between angle brackets (`Saturating<u8>::count_ones`).
const PATH: &str = "core::num::saturating::Saturating";

/// The methods of `Saturating` whose value is the integer's method of the same name.
const SAME_NAMED: [NumMethod; 16] = [
    NumMethod::CountOnes,
    NumMethod::CountZeros,
    NumMethod::LeadingZeros,
    NumMethod::TrailingZeros,
    NumMethod::RotateLeft,
    NumMethod::RotateRight,
    NumMethod::SwapBytes,
    NumMethod::ReverseBits,
    NumMethod::IsPowerOfTwo,
    NumMethod::Signum,
    NumMethod::IsPositive,
    NumMethod::IsNegative,
    NumMethod::ToBe,
    NumMethod::ToLe,
    NumMethod::FromBe,
    NumMethod::FromLe,
];

/// The method of the integer that `Saturating`'s method at `path` is.
pub(super) fn parse(path: &str) -> Option<NumFunction> {
    let (held, name) = path
        .strip_prefix(PATH)?
        .strip_prefix('<')?
        .split_once(">::")?;
    let numeric @ Numeric::Int(_) = Numeric::parse(held)? else {
        return None;
    };
    let method = match name {
        "pow" => NumMethod::SaturatingPow,
        "abs" => NumMethod::SaturatingAbs,
        _ => NumMethod::parse(name).filter(|method| SAME_NAMED.contains(method))?,
    };
    Some(NumFunction::Method(numeric, method))
}

#[cfg(test)]
mod tests {
    use super::super::num::{NumFunction, NumMethod, Numeric};
    use crate::types::IntType;

    #[test]
    fn a_method_is_the_integers_its_impl_calls() {
        assert_eq!(
            NumFunction::parse("core::num::saturating::Saturating<i16>::pow"),
            Some(NumFunction::Method(
                Numeric::Int(IntType::I16),
                NumMethod::SaturatingPow
            ))
        );
        assert_eq!(
            NumFunction::parse("core::num::saturating::Saturating<u8>::count_ones"),
            Some(NumFunction::Method(
                Numeric::Int(IntType::U8),
                NumMethod::CountOnes
            ))
        );
    }

    #[test]
    fn a_method_it_does_not_have_is_none() {
        assert_eq!(
            NumFunction::parse("core::num::saturating::Saturating<u8>::checked_add"),
            None
        );
    }
}
