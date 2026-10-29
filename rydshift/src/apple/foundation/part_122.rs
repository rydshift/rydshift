// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCalendarOptions {
    /// `Foundation.NSCalendar.Options.wrapComponents`.
    pub const WRAP_COMPONENTS: NsCalendarOptions = NsCalendarOptions(1);

    /// `Foundation.NSCalendar.Options.matchStrictly`.
    pub const MATCH_STRICTLY: NsCalendarOptions = NsCalendarOptions(2);

    /// `Foundation.NSCalendar.Options.searchBackwards`.
    pub const SEARCH_BACKWARDS: NsCalendarOptions = NsCalendarOptions(4);

    /// `Foundation.NSCalendar.Options.matchPreviousTimePreservingSmallerUnits`.
    pub const MATCH_PREVIOUS_TIME_PRESERVING_SMALLER_UNITS: NsCalendarOptions =
        NsCalendarOptions(256);

    /// `Foundation.NSCalendar.Options.matchNextTimePreservingSmallerUnits`.
    pub const MATCH_NEXT_TIME_PRESERVING_SMALLER_UNITS: NsCalendarOptions = NsCalendarOptions(512);

    /// `Foundation.NSCalendar.Options.matchNextTime`.
    pub const MATCH_NEXT_TIME: NsCalendarOptions = NsCalendarOptions(1024);

    /// `Foundation.NSCalendar.Options.matchFirst`.
    pub const MATCH_FIRST: NsCalendarOptions = NsCalendarOptions(4096);

    /// `Foundation.NSCalendar.Options.matchLast`.
    pub const MATCH_LAST: NsCalendarOptions = NsCalendarOptions(8192);
}

/// `Foundation.NSCalendar.Unit`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSCalendar.Unit", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCalendarUnit(pub usize);

impl std::ops::BitOr for NsCalendarUnit {
    type Output = NsCalendarUnit;

    fn bitor(self, other: NsCalendarUnit) -> NsCalendarUnit {
        NsCalendarUnit(self.0 | other.0)
    }
}

impl NsCalendarUnit {
    /// `Foundation.NSCalendar.Unit.era`.
    pub const ERA: NsCalendarUnit = NsCalendarUnit(2);

    /// `Foundation.NSCalendar.Unit.year`.
    pub const YEAR: NsCalendarUnit = NsCalendarUnit(4);

    /// `Foundation.NSCalendar.Unit.month`.
    pub const MONTH: NsCalendarUnit = NsCalendarUnit(8);

    /// `Foundation.NSCalendar.Unit.day`.
    pub const DAY: NsCalendarUnit = NsCalendarUnit(16);

    /// `Foundation.NSCalendar.Unit.hour`.
    pub const HOUR: NsCalendarUnit = NsCalendarUnit(32);

    /// `Foundation.NSCalendar.Unit.minute`.
    pub const MINUTE: NsCalendarUnit = NsCalendarUnit(64);

    /// `Foundation.NSCalendar.Unit.second`.
    pub const SECOND: NsCalendarUnit = NsCalendarUnit(128);

    /// `Foundation.NSCalendar.Unit.weekday`.
    pub const WEEKDAY: NsCalendarUnit = NsCalendarUnit(512);

    /// `Foundation.NSCalendar.Unit.weekdayOrdinal`.
    pub const WEEKDAY_ORDINAL: NsCalendarUnit = NsCalendarUnit(1024);

    /// `Foundation.NSCalendar.Unit.quarter`.
    pub const QUARTER: NsCalendarUnit = NsCalendarUnit(2048);

    /// `Foundation.NSCalendar.Unit.weekOfMonth`.
    pub const WEEK_OF_MONTH: NsCalendarUnit = NsCalendarUnit(4096);

    /// `Foundation.NSCalendar.Unit.weekOfYear`.
    pub const WEEK_OF_YEAR: NsCalendarUnit = NsCalendarUnit(8192);

    /// `Foundation.NSCalendar.Unit.yearForWeekOfYear`.
    pub const YEAR_FOR_WEEK_OF_YEAR: NsCalendarUnit = NsCalendarUnit(16384);

    /// `Foundation.NSCalendar.Unit.nanosecond`.
    pub const NANOSECOND: NsCalendarUnit = NsCalendarUnit(32768);

    /// `Foundation.NSCalendar.Unit.dayOfYear`.
    pub const DAY_OF_YEAR: NsCalendarUnit = NsCalendarUnit(65536);

    /// `Foundation.NSCalendar.Unit.calendar`.
    pub const CALENDAR: NsCalendarUnit = NsCalendarUnit(1048576);

    /// `Foundation.NSCalendar.Unit.timeZone`.
    pub const TIME_ZONE: NsCalendarUnit = NsCalendarUnit(2097152);

    /// `Foundation.NSCalendar.Unit.isLeapMonth`.
    pub const IS_LEAP_MONTH: NsCalendarUnit = NsCalendarUnit(1073741824);

    /// `Foundation.NSCalendar.Unit.isRepeatedDay`.
    pub const IS_REPEATED_DAY: NsCalendarUnit = NsCalendarUnit(2147483648);
}

/// `Foundation.NSCharacterSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSCharacterSet"))]
pub struct NsCharacterSet {
    pub(crate) absent: Absent,
}

impl Clone for NsCharacterSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCharacterSet {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCharacterSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCharacterSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCharacterSet {
    /// `Foundation.NSCharacterSet.urlUserAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlUserAllowed"))]
    pub fn url_user_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.urlPasswordAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlPasswordAllowed"))]
    pub fn url_password_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.urlHostAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlHostAllowed"))]
    pub fn url_host_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.urlPathAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlPathAllowed"))]
    pub fn url_path_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.urlQueryAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlQueryAllowed"))]
    pub fn url_query_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.urlFragmentAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlFragmentAllowed"))]
    pub fn url_fragment_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.controlCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "controlCharacters"))]
    pub fn control_characters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.whitespaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "whitespaces"))]
    pub fn whitespaces(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.whitespacesAndNewlines`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "whitespacesAndNewlines")
    )]
    pub fn whitespaces_and_newlines(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.decimalDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decimalDigits"))]
    pub fn decimal_digits(platform: Platform) -> CharacterSet {
        platform.never()
    }
}
