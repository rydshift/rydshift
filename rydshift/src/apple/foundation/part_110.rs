// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCalendar {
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
}

impl NsCalendar {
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

    /// `Foundation.NSCalendar.shortStandaloneQuarterSymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shortStandaloneQuarterSymbols")
    )]
    pub fn short_standalone_quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.amSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "amSymbol"))]
    pub fn am_symbol(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.pmSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pmSymbol"))]
    pub fn pm_symbol(&self) -> String {
        match self.absent {}
    }
}

impl NsCalendar {
    /// `Foundation.NSCalendar.minimumRange(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "minimumRange(of:)"))]
    pub fn minimum_range(&self, unit: NsCalendarUnit) -> NsRange {
        let _ = unit;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.maximumRange(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "maximumRange(of:)"))]
    pub fn maximum_range(&self, unit: NsCalendarUnit) -> NsRange {
        let _ = unit;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.range(of:in:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(of:in:for:)"))]
    pub fn range(&self, smaller: NsCalendarUnit, larger: NsCalendarUnit, date: &Date) -> NsRange {
        let _ = (smaller, larger, date);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.ordinality(of:in:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ordinality(of:in:for:)"))]
    pub fn ordinality(
        &self,
        smaller: NsCalendarUnit,
        larger: NsCalendarUnit,
        date: &Date,
    ) -> isize {
        let _ = (smaller, larger, date);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(from:)"))]
    pub fn date_from(&self, comps: &DateComponents) -> Option<Date> {
        let _ = comps;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.components(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "components(_:from:)"))]
    pub fn components_from(&self, unit_flags: NsCalendarUnit, date: &Date) -> DateComponents {
        let _ = (unit_flags, date);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(byAdding:to:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(byAdding:to:options:)"))]
    pub fn date_by_adding_to_options(
        &self,
        comps: &DateComponents,
        date: &Date,
        opts: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (comps, date, opts);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.components(_:from:to:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "components(_:from:to:options:)")
    )]
    pub fn components_from_to_options_date_date(
        &self,
        unit_flags: NsCalendarUnit,
        starting_date: &Date,
        result_date: &Date,
        opts: NsCalendarOptions,
    ) -> DateComponents {
        let _ = (unit_flags, starting_date, result_date, opts);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.component(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "component(_:from:)"))]
    pub fn component(&self, unit: NsCalendarUnit, date: &Date) -> isize {
        let _ = (unit, date);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.startOfDay(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startOfDay(for:)"))]
    pub fn start_of_day(&self, date: &Date) -> Date {
        let _ = date;
        match self.absent {}
    }
}
