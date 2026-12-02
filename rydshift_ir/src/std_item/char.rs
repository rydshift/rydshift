//! Character operations.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum CharFunction {
    IsAlphabetic,
    IsNumeric,
    IsAlphanumeric,
    IsWhitespace,
    IsUppercase,
    IsLowercase,
    IsAsciiDigit,
    IsAsciiAlphabetic,
    IsAsciiUppercase,
    IsAsciiLowercase,
    EqIgnoreAsciiCase,
    ToLowercase,
    ToUppercase,
    IsAsciiPunctuation,
    ToDigit,
    FromDigit,
    LenUtf8,
    EncodeUtf8,
}

impl CharFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::char::char::is_alphabetic" => Self::IsAlphabetic,
            "core::char::char::is_numeric" => Self::IsNumeric,
            "core::char::char::is_alphanumeric" => Self::IsAlphanumeric,
            "core::char::char::is_whitespace" => Self::IsWhitespace,
            "core::char::char::is_uppercase" => Self::IsUppercase,
            "core::char::char::is_lowercase" => Self::IsLowercase,
            "core::char::char::is_ascii_digit" => Self::IsAsciiDigit,
            "core::char::char::is_ascii_alphabetic" => Self::IsAsciiAlphabetic,
            "core::char::char::is_ascii_uppercase" => Self::IsAsciiUppercase,
            "core::char::char::is_ascii_lowercase" => Self::IsAsciiLowercase,
            "core::char::char::eq_ignore_ascii_case" => Self::EqIgnoreAsciiCase,
            "core::char::char::to_lowercase" => Self::ToLowercase,
            "core::char::char::to_uppercase" => Self::ToUppercase,
            "core::char::char::is_ascii_punctuation" => Self::IsAsciiPunctuation,
            "core::char::char::to_digit" => Self::ToDigit,
            "core::char::char::from_digit"
            | "core::char::convert::from_digit"
            | "core::char::from_digit" => Self::FromDigit,
            "core::char::char::len_utf8" => Self::LenUtf8,
            "core::char::char::encode_utf8" => Self::EncodeUtf8,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::CharFunction;

    #[test]
    fn parses_char_functions() {
        assert_eq!(
            CharFunction::parse("core::char::char::is_whitespace"),
            Some(CharFunction::IsWhitespace)
        );
        assert_eq!(CharFunction::parse("core::char::char::unknown"), None);
    }
}
