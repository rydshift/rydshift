//! Runtime methods shared by scalar values.

use rydshift_ir::std_item::char::CharFunction;

use super::{CharMethod, OptionResultMethod, RangeMethod};

impl OptionResultMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unwrap => "unwrap",
            Self::Expect => "expect",
            Self::UnwrapErr => "unwrapErr",
            Self::UnwrapOr => "unwrapOr",
            Self::IsSome => "isSome",
            Self::IsNone => "isNone",
            Self::IsOk => "isOk",
            Self::IsErr => "isErr",
            Self::Map => "map",
            Self::MapErr => "mapErr",
            Self::AndThen => "andThen",
            Self::OrElse => "orElse",
            Self::Or => "or",
            Self::Filter => "filter",
            Self::UnwrapOrElse => "unwrapOrElse",
            Self::OkOr => "okOr",
            Self::OkOrElse => "okOrElse",
            Self::Take => "take",
            Self::Replace => "replace",
            Self::AsRef => "asRef",
            Self::AsMut => "asMut",
            Self::AsDeref => "asDeref",
            Self::GetOrInsertWith => "getOrInsertWith",
            Self::Zip => "zip",
            Self::Xor => "xor",
            Self::Flatten => "flatten",
            Self::IsSomeAnd => "isSomeAnd",
            Self::IsNoneOr => "isNoneOr",
            Self::MapOr => "mapOr",
            Self::MapOrElse => "mapOrElse",
            Self::Ok => "ok",
            Self::Err => "err",
            Self::Copied => "copied",
            Self::Cloned => "cloned",
            Self::Iter => "iter",
            Self::Insert => "insert",
            Self::GetOrInsert => "getOrInsert",
            Self::GetOrInsertDefault => "getOrInsertDefault",
            Self::IterMut => "iterMut",
            Self::IntoIter => "intoIter",
            Self::TakeIf => "takeIf",
            Self::Unzip => "unzip",
            Self::ExpectErr => "expectErr",
            Self::UnwrapUnchecked => "unwrapUnchecked",
            Self::ExpectUnchecked => "expectUnchecked",
            Self::UnwrapErrUnchecked => "unwrapErrUnchecked",
            Self::ExpectErrUnchecked => "expectErrUnchecked",
        }
    }
}
impl CharMethod {
    /// The runtime function a method of `char` is.
    pub const fn of(function: CharFunction) -> Self {
        match function {
            CharFunction::IsAlphabetic => Self::IsAlphabetic,
            CharFunction::IsNumeric => Self::IsNumeric,
            CharFunction::IsAlphanumeric => Self::IsAlphanumeric,
            CharFunction::IsWhitespace => Self::IsWhitespace,
            CharFunction::IsUppercase => Self::IsUppercase,
            CharFunction::IsLowercase => Self::IsLowercase,
            CharFunction::IsAsciiDigit => Self::IsAsciiDigit,
            CharFunction::IsAsciiAlphabetic => Self::IsAsciiAlphabetic,
            CharFunction::IsAsciiUppercase => Self::IsAsciiUppercase,
            CharFunction::IsAsciiLowercase => Self::IsAsciiLowercase,
            CharFunction::EqIgnoreAsciiCase => Self::EqIgnoreAsciiCase,
            CharFunction::ToLowercase => Self::ToLowercase,
            CharFunction::ToUppercase => Self::ToUppercase,
            CharFunction::IsAsciiPunctuation => Self::IsAsciiPunctuation,
            CharFunction::ToDigit => Self::ToDigit,
            CharFunction::FromDigit => Self::FromDigit,
            CharFunction::LenUtf8 => Self::LenUtf8,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ToU32 => "toU32",
            Self::IsAlphabetic => "isAlphabetic",
            Self::IsNumeric => "isNumeric",
            Self::IsAlphanumeric => "isAlphanumeric",
            Self::IsWhitespace => "isWhitespace",
            Self::IsUppercase => "isUppercase",
            Self::IsLowercase => "isLowercase",
            Self::IsAsciiDigit => "isAsciiDigit",
            Self::IsAsciiAlphabetic => "isAsciiAlphabetic",
            Self::IsAsciiUppercase => "isAsciiUppercase",
            Self::IsAsciiLowercase => "isAsciiLowercase",
            Self::EqIgnoreAsciiCase => "eqIgnoreAsciiCase",
            Self::ToLowercase => "toLowercase",
            Self::ToUppercase => "toUppercase",
            Self::IsAsciiPunctuation => "isAsciiPunctuation",
            Self::ToDigit => "toDigit",
            Self::FromDigit => "fromDigit",
            Self::LenUtf8 => "lenUtf8",
            Self::FromU8 => "fromU8",
            Self::TryFromU32 => "tryFromU32",
        }
    }
}

impl RangeMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Chars => "chars",
            Self::Bounds => "bounds",
            Self::ContainsWith => "containsWith",
            Self::IsEmptyWith => "isEmptyWith",
            Self::Start => "start",
            Self::End => "end",
            Self::IntoInner => "intoInner",
        }
    }
}
