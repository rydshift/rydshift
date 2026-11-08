//! Runtime methods shared by scalar values.

use rydshift_ir::std_item::char::CharFunction;

use super::{CharMethod, RangeMethod};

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
            Self::TryIntoInteger => "tryIntoInteger",
            Self::TryIntoU8 => "tryIntoU8",
            Self::TryIntoU16 => "tryIntoU16",
            Self::TryIntoUsize => "tryIntoUsize",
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
