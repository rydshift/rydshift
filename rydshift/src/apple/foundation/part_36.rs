// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl DateFormatStyleAttributed {
    /// `Foundation.Date.FormatStyle.Attributed.weekday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "weekday(_:)"))]
    pub fn weekday(&self, format: &DateFormatStyleSymbolWeekday) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.hour(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hour(_:)"))]
    pub fn hour(&self, format: &DateFormatStyleSymbolHour) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.minute(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "minute(_:)"))]
    pub fn minute(&self, format: &DateFormatStyleSymbolMinute) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.second(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "second(_:)"))]
    pub fn second(&self, format: &DateFormatStyleSymbolSecond) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.secondFraction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "secondFraction(_:)"))]
    pub fn second_fraction(
        &self,
        format: &DateFormatStyleSymbolSecondFraction,
    ) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.timeZone(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "timeZone(_:)"))]
    pub fn time_zone(&self, format: &DateFormatStyleSymbolTimeZone) -> DateFormatStyleAttributed {
        let _ = format;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.input(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(before:)"))]
    pub fn input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Attributed.input(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(after:)"))]
    pub fn input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle.DateStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.DateStyle")
)]
pub struct DateFormatStyleDateStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleDateStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleDateStyle {
    /// `Foundation.Date.FormatStyle.DateStyle.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleDateStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.DateStyle.numeric`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "numeric"))]
    pub fn numeric(platform: Platform) -> DateFormatStyleDateStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.DateStyle.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleDateStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.DateStyle.long`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "long"))]
    pub fn long(platform: Platform) -> DateFormatStyleDateStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.DateStyle.complete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "complete"))]
    pub fn complete(platform: Platform) -> DateFormatStyleDateStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.DateStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle.Symbol`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol")
)]
pub struct DateFormatStyleSymbol {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbol {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
