// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsCalendar {
    /// `Foundation.NSCalendar.isDateInWeekend(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInWeekend(_:)"))]
    pub fn is_date_in_weekend(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.components(_:from:to:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "components(_:from:to:options:)")
    )]
    pub fn components_from_to_options_date_components_date_components(
        &self,
        unit_flags: NsCalendarUnit,
        starting_date_comp: &DateComponents,
        result_date_comp: &DateComponents,
        options: NsCalendarOptions,
    ) -> DateComponents {
        let _ = (unit_flags, starting_date_comp, result_date_comp, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(byAdding:value:to:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "date(byAdding:value:to:options:)")
    )]
    pub fn date_by_adding_value_to_options(
        &self,
        unit: NsCalendarUnit,
        value: isize,
        date: &Date,
        options: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (unit, value, date, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.nextDate(after:matching:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDate(after:matching:options:)")
    )]
    pub fn next_date_after_matching_options(
        &self,
        date: &Date,
        comps: &DateComponents,
        options: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (date, comps, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.nextDate(after:matching:value:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDate(after:matching:value:options:)")
    )]
    pub fn next_date_after_matching_value_options(
        &self,
        date: &Date,
        unit: NsCalendarUnit,
        value: isize,
        options: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (date, unit, value, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.nextDate(after:matchingHour:minute:second:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDate(after:matchingHour:minute:second:options:)")
    )]
    pub fn next_date_after_matching_hour_minute_second_options(
        &self,
        date: &Date,
        hour_value: isize,
        minute_value: isize,
        second_value: isize,
        options: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (date, hour_value, minute_value, second_value, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(bySettingUnit:value:of:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "date(bySettingUnit:value:of:options:)")
    )]
    pub fn date_by_setting_unit_value_of_options(
        &self,
        unit: NsCalendarUnit,
        v: isize,
        date: &Date,
        opts: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (unit, v, date, opts);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(bySettingHour:minute:second:of:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "date(bySettingHour:minute:second:of:options:)")
    )]
    pub fn date_by_setting_hour_minute_second_of_options(
        &self,
        h: isize,
        m: isize,
        s: isize,
        date: &Date,
        opts: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (h, m, s, date, opts);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(_:matchesComponents:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(_:matchesComponents:)"))]
    pub fn date_matches_components(&self, date: &Date, components: &DateComponents) -> bool {
        let _ = (date, components);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsCalendar> {
        let _ = coder;
        platform.never()
    }
}

impl NsCalendar {
    /// `Foundation.NSCalendar.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
