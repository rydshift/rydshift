// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateIso8601FormatStyle {
    /// `Foundation.Date.ISO8601FormatStyle.timeSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeSeparator"))]
    pub fn time_separator(&self) -> DateIso8601FormatStyleTimeSeparator {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.includingFractionalSeconds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includingFractionalSeconds")
    )]
    pub fn including_fractional_seconds(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.timeZoneSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZoneSeparator"))]
    pub fn time_zone_separator(&self) -> DateIso8601FormatStyleTimeZoneSeparator {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.dateSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateSeparator"))]
    pub fn date_separator(&self) -> DateIso8601FormatStyleDateSeparator {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.dateTimeSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateTimeSeparator"))]
    pub fn date_time_separator(&self) -> DateIso8601FormatStyleDateTimeSeparator {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ISO8601FormatStyle.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.init(dateSeparator:dateTimeSeparator:timeZone:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(dateSeparator:dateTimeSeparator:timeZone:)")
    )]
    pub fn with_date_separator_date_time_separator_time_zone(
        platform: Platform,
        date_separator: DateIso8601FormatStyleDateSeparator,
        date_time_separator: DateIso8601FormatStyleDateTimeSeparator,
        time_zone: &TimeZone,
    ) -> DateIso8601FormatStyle {
        let _ = (date_separator, date_time_separator, time_zone);
        platform.never()
    }

    /// `Foundation.Date.ISO8601FormatStyle.init(dateSeparator:dateTimeSeparator:timeSeparator:timeZoneSeparator:includingFractionalSeconds:timeZone:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(dateSeparator:dateTimeSeparator:timeSeparator:timeZoneSeparator:includingFractionalSeconds:timeZone:)"
        )
    )]
    pub fn with_date_separator_date_time_separator_time_separator_time_zone_separator_including_fractional_seconds_time_zone(
        platform: Platform,
        date_separator: DateIso8601FormatStyleDateSeparator,
        date_time_separator: DateIso8601FormatStyleDateTimeSeparator,
        time_separator: DateIso8601FormatStyleTimeSeparator,
        time_zone_separator: DateIso8601FormatStyleTimeZoneSeparator,
        including_fractional_seconds: bool,
        time_zone: &TimeZone,
    ) -> DateIso8601FormatStyle {
        let _ = (
            date_separator,
            date_time_separator,
            time_separator,
            time_zone_separator,
            including_fractional_seconds,
            time_zone,
        );
        platform.never()
    }

    /// `Foundation.Date.ISO8601FormatStyle.year()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "year()"))]
    pub fn year(&self) -> DateIso8601FormatStyle {
        match self.absent {}
    }
}

impl DateIso8601FormatStyle {
    /// `Foundation.Date.ISO8601FormatStyle.weekOfYear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "weekOfYear()"))]
    pub fn week_of_year(&self) -> DateIso8601FormatStyle {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.month()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "month()"))]
    pub fn month(&self) -> DateIso8601FormatStyle {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.day()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "day()"))]
    pub fn day(&self) -> DateIso8601FormatStyle {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.time(includingFractionalSeconds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "time(includingFractionalSeconds:)")
    )]
    pub fn time(&self, including_fractional_seconds: bool) -> DateIso8601FormatStyle {
        let _ = including_fractional_seconds;
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.dateSeparator(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dateSeparator(_:)"))]
    pub fn date_separator_date_iso8601_format_style_date_separator(
        &self,
        separator: DateIso8601FormatStyleDateSeparator,
    ) -> DateIso8601FormatStyle {
        let _ = separator;
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.dateTimeSeparator(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dateTimeSeparator(_:)"))]
    pub fn date_time_separator_date_iso8601_format_style_date_time_separator(
        &self,
        separator: DateIso8601FormatStyleDateTimeSeparator,
    ) -> DateIso8601FormatStyle {
        let _ = separator;
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.timeSeparator(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "timeSeparator(_:)"))]
    pub fn time_separator_date_iso8601_format_style_time_separator(
        &self,
        separator: DateIso8601FormatStyleTimeSeparator,
    ) -> DateIso8601FormatStyle {
        let _ = separator;
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Date) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.ISO8601FormatStyle.parse(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "parse(_:)", throws))]
    pub fn parse(&self, value: &str) -> Result<Date, Error> {
        let _ = value;
        match self.absent {}
    }
}

impl DateIso8601FormatStyle {
    /// `Foundation.Date.ISO8601FormatStyle.parseStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parseStrategy"))]
    pub fn parse_strategy(&self) -> DateIso8601FormatStyle {
        match self.absent {}
    }
}

/// `Foundation.Date.ISO8601FormatStyle.DateSeparator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Date.ISO8601FormatStyle.DateSeparator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DateIso8601FormatStyleDateSeparator {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dash"))]
    Dash,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "omitted"))]
    Omitted,
}

/// `Foundation.Date.ISO8601FormatStyle.DateTimeSeparator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Date.ISO8601FormatStyle.DateTimeSeparator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DateIso8601FormatStyleDateTimeSeparator {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "space"))]
    Space,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
}

/// `Foundation.Date.ISO8601FormatStyle.TimeSeparator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Date.ISO8601FormatStyle.TimeSeparator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DateIso8601FormatStyleTimeSeparator {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colon"))]
    Colon,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "omitted"))]
    Omitted,
}
