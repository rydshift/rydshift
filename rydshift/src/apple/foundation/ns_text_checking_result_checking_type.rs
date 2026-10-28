// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    absent: Absent,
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

impl NsTimeZone {
    /// `Foundation.NSTimeZone.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.data`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.secondsFromGMT(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "secondsFromGMT(for:)"))]
    pub fn seconds_from_gmt_for(&self, a_date: &Date) -> isize {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.abbreviation(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "abbreviation(for:)"))]
    pub fn abbreviation_for(&self, a_date: &Date) -> Option<String> {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.isDaylightSavingTime(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDaylightSavingTime(for:)"))]
    pub fn is_daylight_saving_time_for(&self, a_date: &Date) -> bool {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.daylightSavingTimeOffset(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "daylightSavingTimeOffset(for:)")
    )]
    pub fn daylight_saving_time_offset_for(&self, a_date: &Date) -> f64 {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.nextDaylightSavingTimeTransition(after:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDaylightSavingTimeTransition(after:)")
    )]
    pub fn next_daylight_saving_time_transition_after(&self, a_date: &Date) -> Option<Date> {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTimeZone> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSTimeZone.system`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "system"))]
    pub fn system(platform: Platform) -> TimeZone {
        platform.never()
    }

    /// `Foundation.NSTimeZone.resetSystemTimeZone()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "resetSystemTimeZone()")
    )]
    pub fn reset_system_time_zone(platform: Platform) {
        platform.never()
    }
}
