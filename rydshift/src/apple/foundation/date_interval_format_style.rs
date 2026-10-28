// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Date.IntervalFormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.IntervalFormatStyle")
)]
pub struct DateIntervalFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateIntervalFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateIntervalFormatStyle {
    /// `Foundation.Date.IntervalFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.Date.IntervalFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `Foundation.Date.IntervalFormatStyle.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `Foundation.Date.IntervalFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.init(date:time:locale:calendar:timeZone:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(date:time:locale:calendar:timeZone:)")
    )]
    pub fn with_date_time_locale_calendar_time_zone(
        platform: Platform,
        date: Option<&DateFormatStyleDateStyle>,
        time: Option<&DateFormatStyleTimeStyle>,
        locale: &Locale,
        calendar: &Calendar,
        time_zone: &TimeZone,
    ) -> DateIntervalFormatStyle {
        let _ = (date, time, locale, calendar, time_zone);
        platform.never()
    }

    /// `Foundation.Date.IntervalFormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DateIntervalFormatStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.year()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "year()"))]
    pub fn year(&self) -> DateIntervalFormatStyle {
        match self.absent {}
    }
}

impl DateIntervalFormatStyle {
    /// `Foundation.Date.IntervalFormatStyle.month(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "month(_:)"))]
    pub fn month(&self, format: &DateFormatStyleSymbolMonth) -> DateIntervalFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.day()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "day()"))]
    pub fn day(&self) -> DateIntervalFormatStyle {
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.weekday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "weekday(_:)"))]
    pub fn weekday(&self, format: &DateFormatStyleSymbolWeekday) -> DateIntervalFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.hour(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hour(_:)"))]
    pub fn hour(&self, format: &DateFormatStyleSymbolHour) -> DateIntervalFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.minute()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "minute()"))]
    pub fn minute(&self) -> DateIntervalFormatStyle {
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.second()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "second()"))]
    pub fn second(&self) -> DateIntervalFormatStyle {
        match self.absent {}
    }

    /// `Foundation.Date.IntervalFormatStyle.timeZone(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "timeZone(_:)"))]
    pub fn time_zone_date_format_style_symbol_time_zone(
        &self,
        format: &DateFormatStyleSymbolTimeZone,
    ) -> DateIntervalFormatStyle {
        let _ = format;
        match self.absent {}
    }
}

/// `Foundation.DateIntervalFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.DateIntervalFormatter")
)]
pub struct DateIntervalFormatter {
    pub(crate) absent: Absent,
}

impl Clone for DateIntervalFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateIntervalFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.DateIntervalFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<DateIntervalFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &DateIntervalFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
