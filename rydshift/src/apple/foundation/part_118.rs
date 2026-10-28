// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCalendar {
    /// `Foundation.NSCalendar.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Calendar {
        platform.never()
    }

    /// `Foundation.NSCalendar.autoupdatingCurrent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoupdatingCurrent")
    )]
    pub fn autoupdating_current(platform: Platform) -> Calendar {
        platform.never()
    }

    /// `Foundation.NSCalendar.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        platform: Platform,
        calendar_identifier_constant: &NsCalendarIdentifier,
    ) -> Option<NsCalendar> {
        let _ = calendar_identifier_constant;
        platform.never()
    }

    /// `Foundation.NSCalendar.init(calendarIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(calendarIdentifier:)"))]
    pub fn with_calendar_identifier(
        platform: Platform,
        ident: &NsCalendarIdentifier,
    ) -> Option<NsCalendar> {
        let _ = ident;
        platform.never()
    }

    /// `Foundation.NSCalendar.calendarIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendarIdentifier"))]
    pub fn calendar_identifier(&self) -> NsCalendarIdentifier {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.NSCalendar.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `Foundation.NSCalendar.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.firstWeekday`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstWeekday"))]
    pub fn first_weekday(&self) -> isize {
        match self.absent {}
    }
}

impl NsCalendar {
    /// Sets `Foundation.NSCalendar.firstWeekday`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstWeekday", set))]
    pub fn set_first_weekday(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.minimumDaysInFirstWeek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDaysInFirstWeek"))]
    pub fn minimum_days_in_first_week(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSCalendar.minimumDaysInFirstWeek`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumDaysInFirstWeek", set)
    )]
    pub fn set_minimum_days_in_first_week(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.eraSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "eraSymbols"))]
    pub fn era_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.longEraSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "longEraSymbols"))]
    pub fn long_era_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.monthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "monthSymbols"))]
    pub fn month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.shortMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortMonthSymbols"))]
    pub fn short_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.veryShortMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "veryShortMonthSymbols"))]
    pub fn very_short_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.standaloneMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standaloneMonthSymbols"))]
    pub fn standalone_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.shortStandaloneMonthSymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shortStandaloneMonthSymbols")
    )]
    pub fn short_standalone_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }
}

impl NsCalendar {
    /// `Foundation.NSCalendar.veryShortStandaloneMonthSymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "veryShortStandaloneMonthSymbols")
    )]
    pub fn very_short_standalone_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.weekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekdaySymbols"))]
    pub fn weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.shortWeekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortWeekdaySymbols"))]
    pub fn short_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.veryShortWeekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "veryShortWeekdaySymbols"))]
    pub fn very_short_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.standaloneWeekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standaloneWeekdaySymbols"))]
    pub fn standalone_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.shortStandaloneWeekdaySymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shortStandaloneWeekdaySymbols")
    )]
    pub fn short_standalone_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.veryShortStandaloneWeekdaySymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "veryShortStandaloneWeekdaySymbols")
    )]
    pub fn very_short_standalone_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.quarterSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "quarterSymbols"))]
    pub fn quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.shortQuarterSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortQuarterSymbols"))]
    pub fn short_quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.standaloneQuarterSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standaloneQuarterSymbols"))]
    pub fn standalone_quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }
}
