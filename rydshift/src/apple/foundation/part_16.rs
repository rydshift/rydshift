// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Calendar {
    /// `Foundation.Calendar.nextWeekend(startingAfter:direction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextWeekend(startingAfter:direction:)")
    )]
    pub fn next_weekend(
        &self,
        date: &Date,
        direction: CalendarSearchDirection,
    ) -> Option<DateInterval> {
        let _ = (date, direction);
        match self.absent {}
    }

    /// `Foundation.Calendar.nextDate(after:matching:matchingPolicy:repeatedTimePolicy:direction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "nextDate(after:matching:matchingPolicy:repeatedTimePolicy:direction:)"
        )
    )]
    pub fn next_date(
        &self,
        date: &Date,
        components: &DateComponents,
        matching_policy: CalendarMatchingPolicy,
        repeated_time_policy: CalendarRepeatedTimePolicy,
        direction: CalendarSearchDirection,
    ) -> Option<Date> {
        let _ = (
            date,
            components,
            matching_policy,
            repeated_time_policy,
            direction,
        );
        match self.absent {}
    }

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
}

impl Calendar {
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
}

impl Calendar {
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

    /// `Foundation.Calendar.standaloneQuarterSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standaloneQuarterSymbols"))]
    pub fn standalone_quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.shortStandaloneQuarterSymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shortStandaloneQuarterSymbols")
    )]
    pub fn short_standalone_quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.amSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "amSymbol"))]
    pub fn am_symbol(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Calendar.pmSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pmSymbol"))]
    pub fn pm_symbol(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.Calendar.MatchingPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Calendar.MatchingPolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CalendarMatchingPolicy {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nextTime"))]
    NextTime,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "nextTimePreservingSmallerComponents")
    )]
    NextTimePreservingSmallerComponents,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "previousTimePreservingSmallerComponents")
    )]
    PreviousTimePreservingSmallerComponents,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "strict"))]
    Strict,
}

/// `Foundation.Calendar.RecurrenceRule`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Calendar.RecurrenceRule")
)]
pub struct CalendarRecurrenceRule {
    pub(crate) absent: Absent,
}

impl Clone for CalendarRecurrenceRule {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
