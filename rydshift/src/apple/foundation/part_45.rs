// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatter {
    /// Sets `Foundation.DateFormatter.dateFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateFormat", set))]
    pub fn set_date_format(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.dateStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateStyle"))]
    pub fn date_style(&self) -> DateFormatterStyle {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.dateStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateStyle", set))]
    pub fn set_date_style(&self, value: DateFormatterStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.timeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeStyle"))]
    pub fn time_style(&self) -> DateFormatterStyle {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.timeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeStyle", set))]
    pub fn set_time_style(&self, value: DateFormatterStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.generatesCalendarDates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "generatesCalendarDates"))]
    pub fn generates_calendar_dates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.generatesCalendarDates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "generatesCalendarDates", set)
    )]
    pub fn set_generates_calendar_dates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.formatterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatterBehavior"))]
    pub fn formatter_behavior(&self) -> DateFormatterBehavior {
        match self.absent {}
    }
}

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
