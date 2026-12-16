//! `str` and `String` operations.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StringFunction {
    New,
    Contains,
    Deref,
    Trim,
    IsEmpty,
    StartsWith,
    Len,
    Capacity,
    Reserve,
    ReserveExact,
    TryReserve,
    TryReserveExact,
    ShrinkToFit,
    ShrinkTo,
    Parse,
    ToUppercase,
    StripPrefix,
    Push,
    Chars,
    PushStr,
    Insert,
    CharIndices,
    Bytes,
    Get,
    /// `str::get_mut`, which lends the text a `SliceIndex<str>` selects.
    GetMut,
    Find,
    Rfind,
    Split,
    SplitWhitespace,
    Lines,
    TrimStart,
    TrimEnd,
    TrimMatches,
    StripSuffix,
    Replace,
    ToLowercase,
    EndsWith,
    Repeat,
    SplitOnce,
    AsBytes,
    ToAsciiUppercase,
    ToAsciiLowercase,
    MakeAsciiUppercase,
    MakeAsciiLowercase,
    EqIgnoreAsciiCase,
    Index,
    Truncate,
    Clear,
    InsertStr,
    Retain,
    Remove,
    Pop,
    SplitOff,
    Drain,
    ReplaceRange,
    TrimStartMatches,
    TrimEndMatches,
}

impl StringFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "alloc::string::String::new" => Self::New,
            "core::str::str::contains" => Self::Contains,
            "core::ops::deref::Deref::deref" => Self::Deref,
            "alloc::string::String::as_str" | "alloc::string::String::as_mut_str" => Self::Deref,
            "core::str::str::trim" => Self::Trim,
            "alloc::string::String::is_empty" | "core::str::str::is_empty" => Self::IsEmpty,
            "core::str::str::starts_with" => Self::StartsWith,
            "alloc::string::String::len" | "core::str::str::len" => Self::Len,
            "alloc::string::String::capacity" => Self::Capacity,
            "alloc::string::String::reserve" => Self::Reserve,
            "alloc::string::String::reserve_exact" => Self::ReserveExact,
            "alloc::string::String::try_reserve" => Self::TryReserve,
            "alloc::string::String::try_reserve_exact" => Self::TryReserveExact,
            "alloc::string::String::shrink_to_fit" => Self::ShrinkToFit,
            "alloc::string::String::shrink_to" => Self::ShrinkTo,
            "core::str::str::parse" => Self::Parse,
            "core::str::str::to_uppercase" => Self::ToUppercase,
            "core::str::str::strip_prefix" => Self::StripPrefix,
            "alloc::string::String::push" => Self::Push,
            "core::str::str::chars" => Self::Chars,
            "alloc::string::String::push_str" => Self::PushStr,
            "alloc::string::String::insert" => Self::Insert,
            "core::str::str::char_indices" => Self::CharIndices,
            "core::str::str::bytes" => Self::Bytes,
            "core::str::str::get" => Self::Get,
            "core::str::str::get_mut" => Self::GetMut,
            "core::str::str::find" => Self::Find,
            "core::str::str::rfind" => Self::Rfind,
            "core::str::str::split" => Self::Split,
            "core::str::str::split_whitespace" => Self::SplitWhitespace,
            "core::str::str::lines" => Self::Lines,
            "core::str::str::trim_start" => Self::TrimStart,
            "core::str::str::trim_end" => Self::TrimEnd,
            "core::str::str::trim_start_matches" | "core::str::str::trim_left_matches" => {
                Self::TrimStartMatches
            }
            "core::str::str::trim_end_matches" | "core::str::str::trim_right_matches" => {
                Self::TrimEndMatches
            }
            "core::str::str::trim_matches" => Self::TrimMatches,
            "core::str::str::strip_suffix" => Self::StripSuffix,
            "core::str::str::replace" => Self::Replace,
            "core::str::str::to_lowercase" => Self::ToLowercase,
            "core::str::str::ends_with" => Self::EndsWith,
            "core::str::str::repeat" => Self::Repeat,
            "core::str::str::split_once" => Self::SplitOnce,
            "core::str::str::as_bytes" => Self::AsBytes,
            "core::str::str::to_ascii_uppercase" => Self::ToAsciiUppercase,
            "core::str::str::to_ascii_lowercase" => Self::ToAsciiLowercase,
            "core::str::str::make_ascii_uppercase" => Self::MakeAsciiUppercase,
            "core::str::str::make_ascii_lowercase" => Self::MakeAsciiLowercase,
            "core::str::str::eq_ignore_ascii_case" => Self::EqIgnoreAsciiCase,
            "alloc::string::String::truncate" => Self::Truncate,
            "alloc::string::String::clear" => Self::Clear,
            "alloc::string::String::insert_str" => Self::InsertStr,
            "alloc::string::String::retain" => Self::Retain,
            "alloc::string::String::remove" => Self::Remove,
            "alloc::string::String::pop" => Self::Pop,
            "alloc::string::String::split_off" => Self::SplitOff,
            "alloc::string::String::drain" => Self::Drain,
            "alloc::string::String::replace_range" => Self::ReplaceRange,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::StringFunction;

    #[test]
    fn parses_string_functions() {
        assert_eq!(
            StringFunction::parse("core::str::str::contains"),
            Some(StringFunction::Contains)
        );
        assert_eq!(StringFunction::parse("core::str::str::unknown"), None);
    }
}
