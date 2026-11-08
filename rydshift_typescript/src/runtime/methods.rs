//! Runtime methods grouped by their exported namespace.

use super::fmt::{FmtMethod, WriterMethod};
use super::{DurationMethod, FloatMethod, FutureMethod, MemMethod, StrMethod, TupleMethod};

/// The runtime's name for a method Rust names `rust_name`: the same words in camel case. A
/// digit never starts a word, so `ln_1p` is `ln1p`.
pub fn member_case(rust_name: &str) -> String {
    let mut member = String::with_capacity(rust_name.len());
    let mut starts_word = false;
    for character in rust_name.chars() {
        if character == '_' {
            starts_word = true;
        } else if starts_word {
            member.extend(character.to_uppercase());
            starts_word = false;
        } else {
            member.push(character);
        }
    }
    member
}

impl FutureMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FromCoroutine => "fromCoroutine",
            Self::Ready => "ready",
            Self::Record => "Future",
            Self::Noop => "noop",
            Self::FromWaker => "fromWaker",
            Self::Waker => "waker",
            Self::Wake => "wake",
            Self::Promise => "promise",
            Self::Caller => "caller",
        }
    }
}

impl DurationMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FromSecs => "fromSecs",
            Self::FromMillis => "fromMillis",
            Self::AsSecs => "asSecs",
            Self::SubsecMillis => "subsecMillis",
            Self::AsMillis => "asMillis",
            Self::Sum => "sum",
            Self::SumSome => "sumSome",
            Self::SumOk => "sumOk",
        }
    }
}

impl TupleMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Copy => "copy",
        }
    }
}

impl WriterMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Arguments => "writeFmt",
            Self::Text => "writeStr",
            Self::Char => "writeChar",
        }
    }
}

impl MemMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Swap => "swap",
            Self::SwapObjects => "swapObjects",
            Self::Replace => "replace",
            Self::ReplaceObject => "replaceObject",
            Self::ReplaceArray => "replaceArray",
            Self::SwapThrough => "swapThrough",
            Self::ReplaceThrough => "replaceThrough",
        }
    }
}

/// A function of the runtime's `Discriminant` namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiscriminantMember {
    Reader,
    Make,
    FromLayout,
}

impl DiscriminantMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reader => "reader",
            Self::Make => "make",
            Self::FromLayout => "fromLayout",
        }
    }
}

impl FloatMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FromStr => "fromStr",
            Self::FromBigInt => "fromBigInt",
        }
    }
}

impl StrMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reserve => "reserve",
            Self::ReserveExact => "reserveExact",
            Self::ShrinkToFit => "shrinkToFit",
            Self::ShrinkTo => "shrinkTo",
            Self::Capacity => "capacity",
            Self::New => "new",
            Self::LentStr => "lentStr",
            Self::From => "from",
            Self::FromChar => "fromChar",
            Self::IntoBytes => "intoBytes",
            Self::Extend => "extend",
            Self::PartialEqStr => "PartialEqStr",
            Self::StrPartialEq => "StrPartialEq",
            Self::Unspecialized => "unspecialized",
            Self::Contains => "contains",
            Self::Trim => "trim",
            Self::IsEmpty => "isEmpty",
            Self::StartsWith => "startsWith",
            Self::Len => "len",
            Self::ToUppercase => "toUppercase",
            Self::StripPrefix => "stripPrefix",
            Self::Push => "push",
            Self::Chars => "chars",
            Self::PushStr => "pushStr",
            Self::Insert => "insert",
            Self::CharIndices => "charIndices",
            Self::CharIndicesWide => "charIndicesWide",
            Self::Bytes => "bytes",
            Self::GetRange => "getRange",
            Self::Find => "find",
            Self::Rfind => "rfind",
            Self::Split => "split",
            Self::SplitWhitespace => "splitWhitespace",
            Self::Lines => "lines",
            Self::TrimStart => "trimStart",
            Self::TrimEnd => "trimEnd",
            Self::TrimMatches => "trimMatches",
            Self::StripSuffix => "stripSuffix",
            Self::Replace => "replace",
            Self::ToLowercase => "toLowercase",
            Self::EndsWith => "endsWith",
            Self::Repeat => "repeat",
            Self::SplitOnce => "splitOnce",
            Self::AsBytes => "asBytes",
            Self::ToAsciiUppercase => "toAsciiUppercase",
            Self::ToAsciiLowercase => "toAsciiLowercase",
            Self::EqIgnoreAsciiCase => "eqIgnoreAsciiCase",
            Self::SliceRange => "sliceRange",
            Self::SliceRangeMut => "sliceRangeMut",
            Self::Truncate => "truncate",
            Self::Clear => "clear",
            Self::InsertStr => "insertStr",
            Self::Retain => "retain",
            Self::Remove => "remove",
            Self::Pop => "pop",
            Self::SplitOff => "splitOff",
            Self::DrainIterRange => "drainIterRange",
            Self::TrimStartMatches => "trimStartMatches",
            Self::TrimEndMatches => "trimEndMatches",
        }
    }
}

impl FmtMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compose => "compose",
            Self::Arg => "arg",
            Self::Count => "count",
            Self::Display => "display",
            Self::Render => "render",
            Self::Error => "error",
            Self::WriteString => "writeString",
            Self::Text => "text",
            Self::Shown => "shown",
            Self::AsStr => "asStr",
            Self::DebugStructFieldsFinish => "debugStructFieldsFinish",
            Self::DebugTupleFieldsFinish => "debugTupleFieldsFinish",
            Self::AssertFailed => "assertFailed",
            Self::OkUnit => "OK_UNIT",
            Self::Format => "format",
            Self::ToString => "toString",
        }
    }
}
