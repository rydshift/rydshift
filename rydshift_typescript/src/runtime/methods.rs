//! Runtime methods grouped by their exported namespace.

use super::fmt::{FmtMethod, WriterMethod};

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
            Self::LocalWaker => "localWaker",
            Self::Ext => "ext",
            Self::WithWaker => "withWaker",
            Self::WithLocalWaker => "withLocalWaker",
            Self::WithExt => "withExt",
            Self::Build => "build",
            Self::Wake => "wake",
            Self::WakeOwned => "wakeOwned",
            Self::Calling => "calling",
            Self::OfRaw => "ofRaw",
            Self::OfParts => "ofParts",
            Self::OfFunction => "ofFunction",
            Self::OfShared => "ofShared",
            Self::RawOfShared => "rawOfShared",
            Self::OfLocalShared => "ofLocalShared",
            Self::RawOfLocalShared => "rawOfLocalShared",
            Self::Data => "data",
            Self::VTable => "vtable",
            Self::WillWake => "willWake",
            Self::WakeByRef => "wakeByRef",
            Self::Of => "of",
            Self::OfStatic => "ofStatic",
            Self::Promoted => "promoted",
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
            Self::Overwrite => "overwrite",
            Self::Relocated => "relocated",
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
            Self::TryReserve => "tryReserve",
            Self::TryReserveExact => "tryReserveExact",
            Self::ShrinkToFit => "shrinkToFit",
            Self::ShrinkTo => "shrinkTo",
            Self::Capacity => "capacity",
            Self::New => "new",
            Self::LentStr => "lentStr",
            Self::PlacedLentStr => "placedLentStr",
            Self::From => "from",
            Self::FromChar => "fromChar",
            Self::IntoBytes => "intoBytes",
            Self::PartialEqPlacedStr => "PartialEqPlacedStr",
            Self::PartialEqStr => "PartialEqStr",
            Self::PlacedStrPartialEq => "PlacedStrPartialEq",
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
            Self::GetRangeMut => "getRangeMut",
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
            Self::PlacedSliceRangeMut => "placedSliceRangeMut",
            Self::Truncate => "truncate",
            Self::Clear => "clear",
            Self::InsertStr => "insertStr",
            Self::Retain => "retain",
            Self::Remove => "remove",
            Self::Pop => "pop",
            Self::SplitOff => "splitOff",
            Self::DrainIterRange => "drainIterRange",
            Self::ReplaceRange => "replaceRange",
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
            Self::Outcome => "outcome",
            Self::Format => "format",
            Self::ToString => "toString",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FutureMethod {
    FromCoroutine,
    Ready,
    Record,
    Noop,
    FromWaker,
    Waker,
    /// What a context gives of what it was built with, and the builder's methods.
    LocalWaker,
    Ext,
    WithWaker,
    WithLocalWaker,
    WithExt,
    Build,
    Wake,
    WakeOwned,
    /// A waker that calls a closure.
    Calling,
    /// A waker made of a raw one, of its parts, of a function pointer, of an `Arc` and of an `Rc`.
    OfRaw,
    OfParts,
    OfFunction,
    OfShared,
    RawOfShared,
    OfLocalShared,
    RawOfLocalShared,
    /// What a waker is made of, and whether another wakes what it does.
    Data,
    VTable,
    WillWake,
    /// A call of `Wake::wake_by_ref`, the impl's own or the trait's.
    WakeByRef,
    /// `RawWaker::new`.
    Of,
    /// `RawWakerVTable::new`, of a static or of a constant.
    OfStatic,
    Promoted,
    /// What drives a future to the promise a JavaScript caller gets.
    Promise,
    /// The caller's location of a `#[track_caller]` async body: the poll's resuming it.
    Caller,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DurationMethod {
    FromSecs,
    FromMillis,
    AsSecs,
    SubsecMillis,
    AsMillis,
    Sum,
    /// A sum of options of durations, which ends at the first `None`.
    SumSome,
    /// A sum of results of durations, which ends at the first `Err`.
    SumOk,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MemMethod {
    Swap,
    SwapObjects,
    Replace,
    ReplaceObject,
    ReplaceArray,
    /// The forms for a reference to a type parameter, which is a `Ref` or an object in place.
    SwapThrough,
    ReplaceThrough,
    /// An assignment to a place whose object stays, and what moves out of one.
    Overwrite,
    Relocated,
}

/// A function of a floating-point namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloatMethod {
    FromStr,
    /// An integer held as a `bigint` cast to the float.
    FromBigInt,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TupleMethod {
    Copy,
}

/// A function of the `Str` namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StrMethod {
    Contains,
    Reserve,
    /// The forms of a `String` held as an object (`RustString`), which keeps its capacity.
    ReserveExact,
    /// `try_reserve` and `try_reserve_exact`, which report what does not fit.
    TryReserve,
    TryReserveExact,
    ShrinkToFit,
    ShrinkTo,
    Capacity,
    New,
    /// A `&mut str` of a `String` held as an object: its writes are the string's.
    LentStr,
    /// `LentStr` where the crate reads the address of text: where the string's buffer lies.
    PlacedLentStr,
    /// A `String` made from text, with room for exactly it.
    From,
    /// A `String` made from a `char`.
    FromChar,
    /// The byte vector a `String` hands its buffer to.
    IntoBytes,
    /// Text with each of an iterable's items appended.
    /// `String == str` and `str == String`, of a `String` held as an object.
    PartialEqPlacedStr,
    PartialEqStr,
    PlacedStrPartialEq,
    StrPartialEq,
    /// A `Display` record without the `to_string` the standard library specializes its type's
    /// by: a reference's, which writes through `Display`.
    Unspecialized,
    Trim,
    IsEmpty,
    StartsWith,
    Len,
    ToUppercase,
    StripPrefix,
    Push,
    Chars,
    PushStr,
    Insert,
    CharIndices,
    /// `char_indices` for a crate whose `usize` is a bigint.
    CharIndicesWide,
    Bytes,
    GetRange,
    /// `get_mut` of a range, a borrow of the text that writes through it.
    GetRangeMut,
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
    EqIgnoreAsciiCase,
    SliceRange,
    SliceRangeMut,
    /// `SliceRangeMut` of a `String` held as an object, where the crate reads the address of text.
    PlacedSliceRangeMut,
    Truncate,
    Clear,
    InsertStr,
    Retain,
    Remove,
    Pop,
    SplitOff,
    DrainIterRange,
    ReplaceRange,
    TrimStartMatches,
    TrimEndMatches,
}
