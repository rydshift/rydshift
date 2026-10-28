// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCalendar {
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
}

impl NsCalendar {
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

    /// `Foundation.NSCalendar.components(in:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "components(in:from:)"))]
    pub fn components_in_from(&self, timezone: &TimeZone, date: &Date) -> DateComponents {
        let _ = (timezone, date);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.compare(_:to:toUnitGranularity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "compare(_:to:toUnitGranularity:)")
    )]
    pub fn compare(&self, date_1: &Date, date_2: &Date, unit: NsCalendarUnit) -> ComparisonResult {
        let _ = (date_1, date_2, unit);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.isDate(_:equalTo:toUnitGranularity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isDate(_:equalTo:toUnitGranularity:)")
    )]
    pub fn is_date_equal_to_to_unit_granularity(
        &self,
        date_1: &Date,
        date_2: &Date,
        unit: NsCalendarUnit,
    ) -> bool {
        let _ = (date_1, date_2, unit);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.isDate(_:inSameDayAs:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDate(_:inSameDayAs:)"))]
    pub fn is_date_in_same_day_as(&self, date_1: &Date, date_2: &Date) -> bool {
        let _ = (date_1, date_2);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.isDateInToday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInToday(_:)"))]
    pub fn is_date_in_today(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.isDateInYesterday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInYesterday(_:)"))]
    pub fn is_date_in_yesterday(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.isDateInTomorrow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInTomorrow(_:)"))]
    pub fn is_date_in_tomorrow(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }
}
