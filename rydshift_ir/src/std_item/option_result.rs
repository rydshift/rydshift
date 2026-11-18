//! Option and Result operations.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum OptionResultFunction {
    /// `Try::from_output`, specialized to the `ControlFlow` the iterator witness uses.
    TryFromOutput,
    /// `Try::branch` of the same: the `ControlFlow` of what it goes on with or stops at.
    TryBranch,
    /// `FromResidual::from_residual` of the same: what stops it.
    TryFromResidual,
    BoolThenSome,
    BoolThen,
    OptionUnwrap,
    OptionExpect,
    OptionIsSome,
    OptionIsNone,
    OptionMap,
    OptionAndThen,
    OptionOrElse,
    OptionOr,
    OptionFilter,
    OptionUnwrapOr,
    OptionUnwrapOrElse,
    OptionUnwrapOrDefault,
    OptionOkOr,
    OptionOkOrElse,
    OptionTake,
    OptionReplace,
    OptionAsRef,
    OptionAsMut,
    OptionAsDeref,
    OptionAsDerefMut,
    OptionGetOrInsertWith,
    OptionZip,
    OptionXor,
    OptionFlatten,
    OptionIsSomeAnd,
    OptionIsNoneOr,
    OptionMapOr,
    OptionMapOrElse,
    OptionCopied,
    OptionCloned,
    OptionIter,
    OptionInsert,
    OptionGetOrInsert,
    OptionGetOrInsertDefault,
    OptionIterMut,
    /// `IntoIterator` of an option by value: an iterator that owns the payload.
    OptionIntoIter,
    OptionTakeIf,
    OptionUnzip,
    ResultUnwrap,
    ResultUnwrapErr,
    ResultIsOk,
    ResultIsErr,
    ResultMapErr,
    ResultMap,
    ResultAndThen,
    ResultUnwrapOr,
    ResultOrElse,
    ResultOk,
    ResultErr,
    ResultAsMut,
    ResultUnwrapOrDefault,
    ResultExpect,
    ResultExpectErr,
    ResultIterMut,
    /// `IntoIterator` of a result by value: an iterator that owns the value, and drops the
    /// error at once.
    ResultIntoIter,
    ResultCloned,
}

impl OptionResultFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::ops::try_trait::Try::from_output" => Self::TryFromOutput,
            "core::ops::try_trait::Try::branch" => Self::TryBranch,
            "core::ops::try_trait::FromResidual::from_residual" => Self::TryFromResidual,
            "core::bool::bool::then_some" => Self::BoolThenSome,
            "core::bool::bool::then" => Self::BoolThen,
            "core::option::Option::unwrap" => Self::OptionUnwrap,
            "core::option::Option::expect" => Self::OptionExpect,
            "core::option::Option::is_some" => Self::OptionIsSome,
            "core::option::Option::is_none" => Self::OptionIsNone,
            "core::option::Option::map" => Self::OptionMap,
            "core::option::Option::and_then" => Self::OptionAndThen,
            "core::option::Option::or_else" => Self::OptionOrElse,
            "core::option::Option::or" => Self::OptionOr,
            "core::option::Option::filter" => Self::OptionFilter,
            "core::option::Option::unwrap_or" => Self::OptionUnwrapOr,
            "core::option::Option::unwrap_or_else" => Self::OptionUnwrapOrElse,
            "core::option::Option::unwrap_or_default" => Self::OptionUnwrapOrDefault,
            "core::option::Option::ok_or" => Self::OptionOkOr,
            "core::option::Option::ok_or_else" => Self::OptionOkOrElse,
            "core::option::Option::take" => Self::OptionTake,
            "core::option::Option::replace" => Self::OptionReplace,
            "core::option::Option::as_ref" => Self::OptionAsRef,
            "core::option::Option::as_mut" => Self::OptionAsMut,
            "core::option::Option::as_deref" => Self::OptionAsDeref,
            "core::option::Option::as_deref_mut" => Self::OptionAsDerefMut,
            "core::option::Option::get_or_insert_with" => Self::OptionGetOrInsertWith,
            "core::option::Option::zip" => Self::OptionZip,
            "core::option::Option::xor" => Self::OptionXor,
            "core::option::Option::flatten" => Self::OptionFlatten,
            "core::option::Option::is_some_and" => Self::OptionIsSomeAnd,
            "core::option::Option::is_none_or" => Self::OptionIsNoneOr,
            "core::option::Option::map_or" => Self::OptionMapOr,
            "core::option::Option::map_or_else" => Self::OptionMapOrElse,
            "core::option::Option::copied" => Self::OptionCopied,
            "core::option::Option::cloned" => Self::OptionCloned,
            "core::option::Option::iter" => Self::OptionIter,
            "core::option::Option::insert" => Self::OptionInsert,
            "core::option::Option::get_or_insert" => Self::OptionGetOrInsert,
            "core::option::Option::get_or_insert_default" => Self::OptionGetOrInsertDefault,
            "core::option::Option::iter_mut" => Self::OptionIterMut,
            "core::option::Option::take_if" => Self::OptionTakeIf,
            "core::option::Option::unzip" => Self::OptionUnzip,
            "core::result::Result::expect" => Self::ResultExpect,
            "core::result::Result::expect_err" => Self::ResultExpectErr,
            "core::result::Result::iter_mut" => Self::ResultIterMut,
            "core::result::Result::cloned" => Self::ResultCloned,
            "core::result::Result::unwrap" => Self::ResultUnwrap,
            "core::result::Result::unwrap_err" => Self::ResultUnwrapErr,
            "core::result::Result::is_ok" => Self::ResultIsOk,
            "core::result::Result::is_err" => Self::ResultIsErr,
            "core::result::Result::map_err" => Self::ResultMapErr,
            "core::result::Result::map" => Self::ResultMap,
            "core::result::Result::and_then" => Self::ResultAndThen,
            "core::result::Result::unwrap_or" => Self::ResultUnwrapOr,
            "core::result::Result::or_else" => Self::ResultOrElse,
            "core::result::Result::ok" => Self::ResultOk,
            "core::result::Result::err" => Self::ResultErr,
            "core::result::Result::as_mut" => Self::ResultAsMut,
            "core::result::Result::unwrap_or_default" => Self::ResultUnwrapOrDefault,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::OptionResultFunction;

    #[test]
    fn parses_option_result_functions() {
        assert_eq!(
            OptionResultFunction::parse("core::result::Result::unwrap"),
            Some(OptionResultFunction::ResultUnwrap)
        );
        assert_eq!(
            OptionResultFunction::parse("core::result::Result::unknown"),
            None
        );
    }
}
