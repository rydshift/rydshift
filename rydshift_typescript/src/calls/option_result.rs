//! Option and Result runtime member selection.

use rydshift_ir::std_item::option_result::OptionResultFunction;

use super::super::runtime::option_result::OptionResultMethod;

pub(crate) fn option_result_method(function: OptionResultFunction) -> OptionResultMethod {
    match function {
        OptionResultFunction::TryFromOutput
        | OptionResultFunction::TryBranch
        | OptionResultFunction::TryFromResidual => OptionResultMethod::IsSome,
        OptionResultFunction::BoolThenSome | OptionResultFunction::BoolThen => {
            OptionResultMethod::IsSome
        }
        OptionResultFunction::OptionUnwrap | OptionResultFunction::ResultUnwrap => {
            OptionResultMethod::Unwrap
        }
        OptionResultFunction::OptionExpect => OptionResultMethod::Expect,
        OptionResultFunction::ResultUnwrapErr => OptionResultMethod::UnwrapErr,
        OptionResultFunction::OptionIsSome => OptionResultMethod::IsSome,
        OptionResultFunction::OptionIsNone => OptionResultMethod::IsNone,
        OptionResultFunction::ResultIsOk => OptionResultMethod::IsOk,
        OptionResultFunction::ResultIsErr => OptionResultMethod::IsErr,
        OptionResultFunction::OptionMap | OptionResultFunction::ResultMap => {
            OptionResultMethod::Map
        }
        OptionResultFunction::ResultMapErr => OptionResultMethod::MapErr,
        OptionResultFunction::OptionAndThen | OptionResultFunction::ResultAndThen => {
            OptionResultMethod::AndThen
        }
        OptionResultFunction::OptionOrElse | OptionResultFunction::ResultOrElse => {
            OptionResultMethod::OrElse
        }
        OptionResultFunction::OptionOr => OptionResultMethod::Or,
        OptionResultFunction::OptionFilter => OptionResultMethod::Filter,
        OptionResultFunction::OptionUnwrapOr | OptionResultFunction::ResultUnwrapOr => {
            OptionResultMethod::UnwrapOr
        }
        OptionResultFunction::OptionUnwrapOrElse => OptionResultMethod::UnwrapOrElse,
        OptionResultFunction::OptionUnwrapOrDefault
        | OptionResultFunction::ResultUnwrapOrDefault => OptionResultMethod::UnwrapOr,
        OptionResultFunction::OptionOkOr => OptionResultMethod::OkOr,
        OptionResultFunction::OptionOkOrElse => OptionResultMethod::OkOrElse,
        OptionResultFunction::OptionTake => OptionResultMethod::Take,
        OptionResultFunction::OptionReplace => OptionResultMethod::Replace,
        OptionResultFunction::OptionAsRef => OptionResultMethod::AsRef,
        OptionResultFunction::OptionAsMut => OptionResultMethod::AsMut,
        OptionResultFunction::OptionAsDeref => OptionResultMethod::AsDeref,
        OptionResultFunction::OptionAsDerefMut => OptionResultMethod::AsMut,
        OptionResultFunction::OptionGetOrInsertWith => OptionResultMethod::GetOrInsertWith,
        OptionResultFunction::OptionZip => OptionResultMethod::Zip,
        OptionResultFunction::OptionXor => OptionResultMethod::Xor,
        OptionResultFunction::OptionFlatten => OptionResultMethod::Flatten,
        OptionResultFunction::OptionIsSomeAnd => OptionResultMethod::IsSomeAnd,
        OptionResultFunction::OptionIsNoneOr => OptionResultMethod::IsNoneOr,
        OptionResultFunction::OptionMapOr => OptionResultMethod::MapOr,
        OptionResultFunction::OptionMapOrElse => OptionResultMethod::MapOrElse,
        OptionResultFunction::ResultOk => OptionResultMethod::Ok,
        OptionResultFunction::ResultErr => OptionResultMethod::Err,
        OptionResultFunction::ResultAsMut => OptionResultMethod::AsMut,
        OptionResultFunction::OptionCopied => OptionResultMethod::Copied,
        OptionResultFunction::OptionCloned => OptionResultMethod::Cloned,
        OptionResultFunction::OptionIter => OptionResultMethod::Iter,
        OptionResultFunction::OptionIntoIter | OptionResultFunction::ResultIntoIter => {
            OptionResultMethod::IntoIter
        }
        OptionResultFunction::OptionInsert => OptionResultMethod::Insert,
        OptionResultFunction::OptionGetOrInsert => OptionResultMethod::GetOrInsert,
        OptionResultFunction::OptionGetOrInsertDefault => OptionResultMethod::GetOrInsertDefault,
        OptionResultFunction::OptionIterMut | OptionResultFunction::ResultIterMut => {
            OptionResultMethod::IterMut
        }
        OptionResultFunction::OptionTakeIf => OptionResultMethod::TakeIf,
        OptionResultFunction::OptionUnzip => OptionResultMethod::Unzip,
        OptionResultFunction::ResultExpect => OptionResultMethod::Expect,
        OptionResultFunction::ResultExpectErr => OptionResultMethod::ExpectErr,
        OptionResultFunction::ResultCloned => OptionResultMethod::Cloned,
    }
}
