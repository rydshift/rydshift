// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Calendar {
    /// `Foundation.Calendar.date(byAdding:to:wrappingComponents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "date(byAdding:to:wrappingComponents:)")
    )]
    pub fn date_by_adding_to_wrapping_components(
        &self,
        components: &DateComponents,
        date: &Date,
        wrapping_components: bool,
    ) -> Option<Date> {
        let _ = (components, date, wrapping_components);
        match self.absent {}
    }

    /// `Foundation.Calendar.date(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(from:)"))]
    pub fn date_from(&self, components: &DateComponents) -> Option<Date> {
        let _ = components;
        match self.absent {}
    }

    /// `Foundation.Calendar.dateComponents(in:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dateComponents(in:from:)"))]
    pub fn date_components(&self, time_zone: &TimeZone, date: &Date) -> DateComponents {
        let _ = (time_zone, date);
        match self.absent {}
    }

    /// `Foundation.Calendar.startOfDay(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startOfDay(for:)"))]
    pub fn start_of_day(&self, date: &Date) -> Date {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.isDate(_:inSameDayAs:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDate(_:inSameDayAs:)"))]
    pub fn is_date(&self, date_1: &Date, date_2: &Date) -> bool {
        let _ = (date_1, date_2);
        match self.absent {}
    }

    /// `Foundation.Calendar.isDateInToday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInToday(_:)"))]
    pub fn is_date_in_today(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.isDateInYesterday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInYesterday(_:)"))]
    pub fn is_date_in_yesterday(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.isDateInTomorrow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInTomorrow(_:)"))]
    pub fn is_date_in_tomorrow(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.isDateInWeekend(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInWeekend(_:)"))]
    pub fn is_date_in_weekend(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.dateIntervalOfWeekend(containing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dateIntervalOfWeekend(containing:)")
    )]
    pub fn date_interval_of_weekend(&self, date: &Date) -> Option<DateInterval> {
        let _ = date;
        match self.absent {}
    }
}

impl Calendar {
    /// `Foundation.Calendar.date(_:matchesComponents:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(_:matchesComponents:)"))]
    pub fn date_matches_components(&self, date: &Date, components: &DateComponents) -> bool {
        let _ = (date, components);
        match self.absent {}
    }

    /// `Foundation.Calendar.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Calendar.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Calendar.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Calendar.eraSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "eraSymbols"))]
    pub fn era_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.longEraSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "longEraSymbols"))]
    pub fn long_era_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.monthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "monthSymbols"))]
    pub fn month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.shortMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortMonthSymbols"))]
    pub fn short_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.veryShortMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "veryShortMonthSymbols"))]
    pub fn very_short_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.standaloneMonthSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standaloneMonthSymbols"))]
    pub fn standalone_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }
}

impl Calendar {
    /// `Foundation.Calendar.shortStandaloneMonthSymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shortStandaloneMonthSymbols")
    )]
    pub fn short_standalone_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.veryShortStandaloneMonthSymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "veryShortStandaloneMonthSymbols")
    )]
    pub fn very_short_standalone_month_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.weekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekdaySymbols"))]
    pub fn weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.shortWeekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortWeekdaySymbols"))]
    pub fn short_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.veryShortWeekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "veryShortWeekdaySymbols"))]
    pub fn very_short_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.standaloneWeekdaySymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standaloneWeekdaySymbols"))]
    pub fn standalone_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.shortStandaloneWeekdaySymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shortStandaloneWeekdaySymbols")
    )]
    pub fn short_standalone_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.veryShortStandaloneWeekdaySymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "veryShortStandaloneWeekdaySymbols")
    )]
    pub fn very_short_standalone_weekday_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.quarterSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "quarterSymbols"))]
    pub fn quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.shortQuarterSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortQuarterSymbols"))]
    pub fn short_quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }
}
