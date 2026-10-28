// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStringStringInterpolation {
    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(week:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(week:)"))]
    pub fn append_interpolation_week(&mut self, week: &DateFormatStyleSymbolWeek) {
        let _ = week;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(day:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(day:)"))]
    pub fn append_interpolation_day(&mut self, day: &DateFormatStyleSymbolDay) {
        let _ = day;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(dayOfYear:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(dayOfYear:)")
    )]
    pub fn append_interpolation_day_of_year(
        &mut self,
        day_of_year: &DateFormatStyleSymbolDayOfYear,
    ) {
        let _ = day_of_year;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(weekday:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(weekday:)")
    )]
    pub fn append_interpolation_weekday(&mut self, weekday: &DateFormatStyleSymbolWeekday) {
        let _ = weekday;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(standaloneWeekday:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(standaloneWeekday:)")
    )]
    pub fn append_interpolation_standalone_weekday(
        &mut self,
        standalone_weekday: &DateFormatStyleSymbolStandaloneWeekday,
    ) {
        let _ = standalone_weekday;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(dayPeriod:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(dayPeriod:)")
    )]
    pub fn append_interpolation_day_period(&mut self, day_period: &DateFormatStyleSymbolDayPeriod) {
        let _ = day_period;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(hour:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(hour:)"))]
    pub fn append_interpolation_hour(&mut self, hour: &DateFormatStyleSymbolVerbatimHour) {
        let _ = hour;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(minute:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(minute:)")
    )]
    pub fn append_interpolation_minute(&mut self, minute: &DateFormatStyleSymbolMinute) {
        let _ = minute;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(second:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(second:)")
    )]
    pub fn append_interpolation_second(&mut self, second: &DateFormatStyleSymbolSecond) {
        let _ = second;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(secondFraction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(secondFraction:)")
    )]
    pub fn append_interpolation_second_fraction(
        &mut self,
        second_fraction: &DateFormatStyleSymbolSecondFraction,
    ) {
        let _ = second_fraction;
        match self.absent {}
    }
}

impl DateFormatStringStringInterpolation {
    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(timeZone:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(timeZone:)")
    )]
    pub fn append_interpolation_time_zone(&mut self, time_zone: &DateFormatStyleSymbolTimeZone) {
        let _ = time_zone;
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle")
)]
pub struct DateFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyle {
    /// `Foundation.Date.FormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.Date.FormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `Foundation.Date.FormatStyle.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `Foundation.Date.FormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.capitalizationContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capitalizationContext"))]
    pub fn capitalization_context(&self) -> FormatStyleCapitalizationContext {
        match self.absent {}
    }

    /// Sets `Foundation.Date.FormatStyle.capitalizationContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "capitalizationContext", set)
    )]
    pub fn set_capitalization_context(&mut self, value: &FormatStyleCapitalizationContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.init(date:time:locale:calendar:timeZone:capitalizationContext:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(date:time:locale:calendar:timeZone:capitalizationContext:)"
        )
    )]
    pub fn with_date_time_locale_calendar_time_zone_capitalization_context(
        platform: Platform,
        date: Option<&DateFormatStyleDateStyle>,
        time: Option<&DateFormatStyleTimeStyle>,
        locale: &Locale,
        calendar: &Calendar,
        time_zone: &TimeZone,
        capitalization_context: &FormatStyleCapitalizationContext,
    ) -> DateFormatStyle {
        let _ = (
            date,
            time,
            locale,
            calendar,
            time_zone,
            capitalization_context,
        );
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.attributedStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedStyle"))]
    pub fn attributed_style(&self) -> DateFormatStyleAttributed {
        match self.absent {}
    }
}
