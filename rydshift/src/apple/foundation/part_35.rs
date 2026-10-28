// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl DateFormatStyle {
    /// `Foundation.Date.FormatStyle.era(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "era(_:)"))]
    pub fn era(&self, format: &DateFormatStyleSymbolEra) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.year(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "year(_:)"))]
    pub fn year(&self, format: &DateFormatStyleSymbolYear) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.quarter(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "quarter(_:)"))]
    pub fn quarter(&self, format: &DateFormatStyleSymbolQuarter) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.month(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "month(_:)"))]
    pub fn month(&self, format: &DateFormatStyleSymbolMonth) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.week(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "week(_:)"))]
    pub fn week(&self, format: &DateFormatStyleSymbolWeek) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.day(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "day(_:)"))]
    pub fn day(&self, format: &DateFormatStyleSymbolDay) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.dayOfYear(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dayOfYear(_:)"))]
    pub fn day_of_year(&self, format: &DateFormatStyleSymbolDayOfYear) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.weekday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "weekday(_:)"))]
    pub fn weekday(&self, format: &DateFormatStyleSymbolWeekday) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.hour(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hour(_:)"))]
    pub fn hour(&self, format: &DateFormatStyleSymbolHour) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.minute(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "minute(_:)"))]
    pub fn minute(&self, format: &DateFormatStyleSymbolMinute) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }
}
