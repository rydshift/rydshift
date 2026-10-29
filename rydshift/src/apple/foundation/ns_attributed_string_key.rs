// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSAttributedString.Key`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.Key")
)]
pub struct NsAttributedStringKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAttributedStringKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.inlinePresentationIntent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inlinePresentationIntent")
    )]
    pub fn inline_presentation_intent(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.alternateDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alternateDescription")
    )]
    pub fn alternate_description(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.imageURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imageURL"))]
    pub fn image_url(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.languageIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "languageIdentifier"))]
    pub fn language_identifier(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.markdownSourcePosition`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "markdownSourcePosition")
    )]
    pub fn markdown_source_position(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.replacementIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "replacementIndex"))]
    pub fn replacement_index(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.morphology`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "morphology"))]
    pub fn morphology(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.inflectionRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inflectionRule"))]
    pub fn inflection_rule(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.agreeWithArgument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "agreeWithArgument"))]
    pub fn agree_with_argument(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.agreeWithConcept`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "agreeWithConcept"))]
    pub fn agree_with_concept(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.referentConcept`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "referentConcept"))]
    pub fn referent_concept(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.inflectionAlternative`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inflectionAlternative")
    )]
    pub fn inflection_alternative(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.localizedNumberFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "localizedNumberFormat")
    )]
    pub fn localized_number_format(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.listItemDelimiter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "listItemDelimiter",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn list_item_delimiter(platform: Platform, since: Since26_0) -> NsAttributedStringKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.presentationIntentAttributeName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "presentationIntentAttributeName")
    )]
    pub fn presentation_intent_attribute_name(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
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
