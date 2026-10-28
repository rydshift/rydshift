// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStyle {
    /// `Foundation.Date.FormatStyle.second(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "second(_:)"))]
    pub fn second(&self, format: &DateFormatStyleSymbolSecond) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.secondFraction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "secondFraction(_:)"))]
    pub fn second_fraction(&self, format: &DateFormatStyleSymbolSecondFraction) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.timeZone(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "timeZone(_:)"))]
    pub fn time_zone_date_format_style_symbol_time_zone(
        &self,
        format: &DateFormatStyleSymbolTimeZone,
    ) -> DateFormatStyle {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Date) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DateFormatStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.parse(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "parse(_:)", throws))]
    pub fn parse(&self, value: &str) -> Result<Date, Error> {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.parseStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parseStrategy"))]
    pub fn parse_strategy(&self) -> DateFormatStyle {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }
}

impl DateFormatStyle {
    /// `Foundation.Date.FormatStyle.input(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(before:)"))]
    pub fn input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.input(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(after:)"))]
    pub fn input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle.Attributed`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Attributed")
)]
pub struct DateFormatStyleAttributed {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleAttributed {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleAttributed {
    /// `Foundation.Date.FormatStyle.Attributed.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Date) -> AttributedString {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale(&self, locale: &Locale) -> DateFormatStyleAttributed {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.era(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "era(_:)"))]
    pub fn era(&self, format: &DateFormatStyleSymbolEra) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.year(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "year(_:)"))]
    pub fn year(&self, format: &DateFormatStyleSymbolYear) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.quarter(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "quarter(_:)"))]
    pub fn quarter(&self, format: &DateFormatStyleSymbolQuarter) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.month(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "month(_:)"))]
    pub fn month(&self, format: &DateFormatStyleSymbolMonth) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.week(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "week(_:)"))]
    pub fn week(&self, format: &DateFormatStyleSymbolWeek) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.day(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "day(_:)"))]
    pub fn day(&self, format: &DateFormatStyleSymbolDay) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.dayOfYear(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dayOfYear(_:)"))]
    pub fn day_of_year(
        &self,
        format: &DateFormatStyleSymbolDayOfYear,
    ) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }
}
