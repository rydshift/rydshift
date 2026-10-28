// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStringStringInterpolation {
    /// `Foundation.Date.FormatString.StringInterpolation.init(literalCapacity:interpolationCount:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(literalCapacity:interpolationCount:)")
    )]
    pub fn with_literal_capacity_interpolation_count(
        platform: Platform,
        literal_capacity: isize,
        interpolation_count: isize,
    ) -> DateFormatStringStringInterpolation {
        let _ = (literal_capacity, interpolation_count);
        platform.never()
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendLiteral(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendLiteral(_:)"))]
    pub fn append_literal(&mut self, literal: &str) {
        let _ = literal;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(era:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(era:)"))]
    pub fn append_interpolation_era(&mut self, era: &DateFormatStyleSymbolEra) {
        let _ = era;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(year:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(year:)"))]
    pub fn append_interpolation_year(&mut self, year: &DateFormatStyleSymbolYear) {
        let _ = year;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(yearForWeekOfYear:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(yearForWeekOfYear:)")
    )]
    pub fn append_interpolation_year_for_week_of_year(
        &mut self,
        year_for_week_of_year: &DateFormatStyleSymbolYearForWeekOfYear,
    ) {
        let _ = year_for_week_of_year;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(cyclicYear:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(cyclicYear:)")
    )]
    pub fn append_interpolation_cyclic_year(
        &mut self,
        cyclic_year: &DateFormatStyleSymbolCyclicYear,
    ) {
        let _ = cyclic_year;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(quarter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(quarter:)")
    )]
    pub fn append_interpolation_quarter(&mut self, quarter: &DateFormatStyleSymbolQuarter) {
        let _ = quarter;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(standaloneQuarter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(standaloneQuarter:)")
    )]
    pub fn append_interpolation_standalone_quarter(
        &mut self,
        standalone_quarter: &DateFormatStyleSymbolStandaloneQuarter,
    ) {
        let _ = standalone_quarter;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(month:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(month:)"))]
    pub fn append_interpolation_month(&mut self, month: &DateFormatStyleSymbolMonth) {
        let _ = month;
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.StringInterpolation.appendInterpolation(standaloneMonth:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(standaloneMonth:)")
    )]
    pub fn append_interpolation_standalone_month(
        &mut self,
        standalone_month: &DateFormatStyleSymbolStandaloneMonth,
    ) {
        let _ = standalone_month;
        match self.absent {}
    }
}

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
