// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextCheckingResult {
    /// `Foundation.NSTextCheckingResult.linkCheckingResult(range:url:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "linkCheckingResult(range:url:)")
    )]
    pub fn link_checking_result(
        platform: Platform,
        range: NsRange,
        url: &Url,
    ) -> NsTextCheckingResult {
        let _ = (range, url);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.quoteCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "quoteCheckingResult(range:replacementString:)")
    )]
    pub fn quote_checking_result(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.dashCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "dashCheckingResult(range:replacementString:)")
    )]
    pub fn dash_checking_result(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.replacementCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "replacementCheckingResult(range:replacementString:)"
        )
    )]
    pub fn replacement_checking_result(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.correctionCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "correctionCheckingResult(range:replacementString:)")
    )]
    pub fn correction_checking_result_range_replacement_string(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.correctionCheckingResult(range:replacementString:alternativeStrings:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "correctionCheckingResult(range:replacementString:alternativeStrings:)"
        )
    )]
    pub fn correction_checking_result_range_replacement_string_alternative_strings(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
        alternative_strings: &[&str],
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string, alternative_strings);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.phoneNumberCheckingResult(range:phoneNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "phoneNumberCheckingResult(range:phoneNumber:)")
    )]
    pub fn phone_number_checking_result(
        platform: Platform,
        range: NsRange,
        phone_number: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, phone_number);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextCheckingResult {
        platform.never()
    }
}

/// `Foundation.NSTextCheckingResult.CheckingType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSTextCheckingResult.CheckingType", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextCheckingResultCheckingType(pub u64);

impl NsTextCheckingResultCheckingType {
    /// `Foundation.NSTextCheckingResult.CheckingType.allSystemTypes`.
    pub const ALL_SYSTEM_TYPES: NsTextCheckingResultCheckingType =
        NsTextCheckingResultCheckingType(4294967295);

    /// `Foundation.NSTextCheckingResult.CheckingType.allCustomTypes`.
    pub const ALL_CUSTOM_TYPES: NsTextCheckingResultCheckingType =
        NsTextCheckingResultCheckingType(18446744069414584320);

    /// `Foundation.NSTextCheckingResult.CheckingType.allTypes`.
    pub const ALL_TYPES: NsTextCheckingResultCheckingType =
        NsTextCheckingResultCheckingType(18446744073709551615);

    /// `Foundation.NSTextCheckingResult.CheckingType.orthography`.
    pub const ORTHOGRAPHY: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(1);

    /// `Foundation.NSTextCheckingResult.CheckingType.spelling`.
    pub const SPELLING: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(2);

    /// `Foundation.NSTextCheckingResult.CheckingType.grammar`.
    pub const GRAMMAR: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(4);

    /// `Foundation.NSTextCheckingResult.CheckingType.date`.
    pub const DATE: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(8);

    /// `Foundation.NSTextCheckingResult.CheckingType.address`.
    pub const ADDRESS: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(16);

    /// `Foundation.NSTextCheckingResult.CheckingType.link`.
    pub const LINK: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(32);

    /// `Foundation.NSTextCheckingResult.CheckingType.quote`.
    pub const QUOTE: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(64);

    /// `Foundation.NSTextCheckingResult.CheckingType.dash`.
    pub const DASH: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(128);

    /// `Foundation.NSTextCheckingResult.CheckingType.replacement`.
    pub const REPLACEMENT: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(256);

    /// `Foundation.NSTextCheckingResult.CheckingType.correction`.
    pub const CORRECTION: NsTextCheckingResultCheckingType = NsTextCheckingResultCheckingType(512);

    /// `Foundation.NSTextCheckingResult.CheckingType.regularExpression`.
    pub const REGULAR_EXPRESSION: NsTextCheckingResultCheckingType =
        NsTextCheckingResultCheckingType(1024);

    /// `Foundation.NSTextCheckingResult.CheckingType.phoneNumber`.
    pub const PHONE_NUMBER: NsTextCheckingResultCheckingType =
        NsTextCheckingResultCheckingType(2048);

    /// `Foundation.NSTextCheckingResult.CheckingType.transitInformation`.
    pub const TRANSIT_INFORMATION: NsTextCheckingResultCheckingType =
        NsTextCheckingResultCheckingType(4096);
}

impl std::ops::BitOr for NsTextCheckingResultCheckingType {
    type Output = NsTextCheckingResultCheckingType;

    fn bitor(self, other: NsTextCheckingResultCheckingType) -> NsTextCheckingResultCheckingType {
        NsTextCheckingResultCheckingType(self.0 | other.0)
    }
}

/// `Foundation.NSTimeZone`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSTimeZone"))]
pub struct NsTimeZone {
    pub(crate) absent: Absent,
}

impl Clone for NsTimeZone {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTimeZone {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSTimeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTimeZone> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTimeZone) -> bool {
        let _ = other;
        match self.absent {}
    }
}
