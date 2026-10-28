// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Date.ISO8601FormatStyle.TimeZoneSeparator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Date.ISO8601FormatStyle.TimeZoneSeparator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DateIso8601FormatStyleTimeZoneSeparator {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colon"))]
    Colon,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "omitted"))]
    Omitted,
}

/// `Foundation.Date.ParseStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.ParseStrategy")
)]
pub struct DateParseStrategy {
    pub(crate) absent: Absent,
}

impl Clone for DateParseStrategy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateParseStrategy {
    /// `Foundation.Date.ParseStrategy.isLenient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLenient"))]
    pub fn is_lenient(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ParseStrategy.isLenient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLenient", set))]
    pub fn set_is_lenient(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ParseStrategy.twoDigitStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "twoDigitStartDate"))]
    pub fn two_digit_start_date(&self) -> Date {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ParseStrategy.twoDigitStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "twoDigitStartDate", set))]
    pub fn set_two_digit_start_date(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ParseStrategy.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ParseStrategy.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ParseStrategy.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ParseStrategy.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ParseStrategy.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ParseStrategy.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }
}

impl DateParseStrategy {
    /// `Foundation.Date.ParseStrategy.format`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "format"))]
    pub fn format(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Date.ParseStrategy.init(format:locale:timeZone:calendar:isLenient:twoDigitStartDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(format:locale:timeZone:calendar:isLenient:twoDigitStartDate:)"
        )
    )]
    pub fn with_format_locale_time_zone_calendar_is_lenient_two_digit_start_date(
        platform: Platform,
        format: &DateFormatString,
        locale: Option<&Locale>,
        time_zone: &TimeZone,
        calendar: &Calendar,
        is_lenient: bool,
        two_digit_start_date: &Date,
    ) -> DateParseStrategy {
        let _ = (
            format,
            locale,
            time_zone,
            calendar,
            is_lenient,
            two_digit_start_date,
        );
        platform.never()
    }

    /// `Foundation.Date.ParseStrategy.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.ParseStrategy.parse(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "parse(_:)", throws))]
    pub fn parse(&self, value: &str) -> Result<Date, Error> {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.Date.RelativeFormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.RelativeFormatStyle")
)]
pub struct DateRelativeFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateRelativeFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateRelativeFormatStyle {
    /// `Foundation.Date.RelativeFormatStyle.presentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentation"))]
    pub fn presentation(&self) -> DateRelativeFormatStylePresentation {
        match self.absent {}
    }

    /// Sets `Foundation.Date.RelativeFormatStyle.presentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentation", set))]
    pub fn set_presentation(&mut self, value: &DateRelativeFormatStylePresentation) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.RelativeFormatStyle.unitsStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsStyle"))]
    pub fn units_style(&self) -> DateRelativeFormatStyleUnitsStyle {
        match self.absent {}
    }

    /// Sets `Foundation.Date.RelativeFormatStyle.unitsStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsStyle", set))]
    pub fn set_units_style(&mut self, value: &DateRelativeFormatStyleUnitsStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.RelativeFormatStyle.capitalizationContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capitalizationContext"))]
    pub fn capitalization_context(&self) -> FormatStyleCapitalizationContext {
        match self.absent {}
    }

    /// Sets `Foundation.Date.RelativeFormatStyle.capitalizationContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "capitalizationContext", set)
    )]
    pub fn set_capitalization_context(&mut self, value: &FormatStyleCapitalizationContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.RelativeFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.Date.RelativeFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.RelativeFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `Foundation.Date.RelativeFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }
}
