// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Date.FormatString`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatString")
)]
pub struct DateFormatString {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatString {
    /// `Foundation.Date.FormatString.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatString.init(stringInterpolation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringInterpolation:)"))]
    pub fn with_string_interpolation(
        platform: Platform,
        string_interpolation: &DateFormatStringStringInterpolation,
    ) -> DateFormatString {
        let _ = string_interpolation;
        platform.never()
    }

    /// `Foundation.Date.FormatString.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> DateFormatString {
        let _ = value;
        platform.never()
    }
}

/// `Foundation.Date.FormatString.StringInterpolation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatString.StringInterpolation")
)]
pub struct DateFormatStringStringInterpolation {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStringStringInterpolation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
