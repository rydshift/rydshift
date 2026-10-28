// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatter {
    /// Sets `Foundation.DateFormatter.formatterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatterBehavior", set))]
    pub fn set_formatter_behavior(&self, value: DateFormatterBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.isLenient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLenient"))]
    pub fn is_lenient(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.isLenient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLenient", set))]
    pub fn set_is_lenient(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.twoDigitStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "twoDigitStartDate"))]
    pub fn two_digit_start_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.twoDigitStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "twoDigitStartDate", set))]
    pub fn set_two_digit_start_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.defaultDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultDate"))]
    pub fn default_date(&self) -> Option<Date> {
        match self.absent {}
    }
}

impl DateFormatter {
    /// Sets `Foundation.DateFormatter.defaultDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultDate", set))]
    pub fn set_default_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.eraSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "eraSymbols"))]
    pub fn era_symbols(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.eraSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "eraSymbols", set))]
    pub fn set_era_symbols(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.monthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "monthSymbols"))]
    pub fn month_symbols(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.monthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "monthSymbols", set))]
    pub fn set_month_symbols(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.shortMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortMonthSymbols"))]
    pub fn short_month_symbols(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.shortMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortMonthSymbols", set))]
    pub fn set_short_month_symbols(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.weekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekdaySymbols"))]
    pub fn weekday_symbols(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.weekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekdaySymbols", set))]
    pub fn set_weekday_symbols(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.shortWeekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortWeekdaySymbols"))]
    pub fn short_weekday_symbols(&self) -> Option<Vec<String>> {
        match self.absent {}
    }
}

impl DateFormatter {
    /// Sets `Foundation.DateFormatter.shortWeekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortWeekdaySymbols", set))]
    pub fn set_short_weekday_symbols(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.amSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "amSymbol"))]
    pub fn am_symbol(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.amSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "amSymbol", set))]
    pub fn set_am_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.pmSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pmSymbol"))]
    pub fn pm_symbol(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.pmSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pmSymbol", set))]
    pub fn set_pm_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.longEraSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "longEraSymbols"))]
    pub fn long_era_symbols(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.longEraSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "longEraSymbols", set))]
    pub fn set_long_era_symbols(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.veryShortMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "veryShortMonthSymbols"))]
    pub fn very_short_month_symbols(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.veryShortMonthSymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "veryShortMonthSymbols", set)
    )]
    pub fn set_very_short_month_symbols(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.standaloneMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standaloneMonthSymbols"))]
    pub fn standalone_month_symbols(&self) -> Option<Vec<String>> {
        match self.absent {}
    }
}
