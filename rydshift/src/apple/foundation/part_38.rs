// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStyleSymbolDayPeriod {
    /// `Foundation.Date.FormatStyle.Symbol.DayPeriod.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.DayPeriod.standard(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "standard(_:)"))]
    pub fn standard(
        platform: Platform,
        width: DateFormatStyleSymbolDayPeriodWidth,
    ) -> DateFormatStyleSymbolDayPeriod {
        let _ = width;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.DayPeriod.with12s(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "with12s(_:)"))]
    pub fn with12_s(
        platform: Platform,
        width: DateFormatStyleSymbolDayPeriodWidth,
    ) -> DateFormatStyleSymbolDayPeriod {
        let _ = width;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.DayPeriod.conversational(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "conversational(_:)"))]
    pub fn conversational(
        platform: Platform,
        width: DateFormatStyleSymbolDayPeriodWidth,
    ) -> DateFormatStyleSymbolDayPeriod {
        let _ = width;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.DayPeriod.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolDayPeriod {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.DayPeriod.Width`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Date.FormatStyle.Symbol.DayPeriod.Width")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DateFormatStyleSymbolDayPeriodWidth {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "abbreviated"))]
    Abbreviated,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "wide"))]
    Wide,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "narrow"))]
    Narrow,
}

/// `Foundation.Date.FormatStyle.Symbol.Era`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Era")
)]
pub struct DateFormatStyleSymbolEra {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolEra {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolEra {
    /// `Foundation.Date.FormatStyle.Symbol.Era.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Era.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleSymbolEra {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Era.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateFormatStyleSymbolEra {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Era.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateFormatStyleSymbolEra {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Era.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolEra {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Hour`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Hour")
)]
pub struct DateFormatStyleSymbolHour {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolHour {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolHour {
    /// `Foundation.Date.FormatStyle.Symbol.Hour.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.defaultDigits(amPM:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "defaultDigits(amPM:)"))]
    pub fn default_digits(
        platform: Platform,
        am_pm: &DateFormatStyleSymbolHourAmpmStyle,
    ) -> DateFormatStyleSymbolHour {
        let _ = am_pm;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.twoDigits(amPM:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "twoDigits(amPM:)"))]
    pub fn two_digits(
        platform: Platform,
        am_pm: &DateFormatStyleSymbolHourAmpmStyle,
    ) -> DateFormatStyleSymbolHour {
        let _ = am_pm;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.conversationalDefaultDigits(amPM:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "conversationalDefaultDigits(amPM:)")
    )]
    pub fn conversational_default_digits(
        platform: Platform,
        am_pm: &DateFormatStyleSymbolHourAmpmStyle,
    ) -> DateFormatStyleSymbolHour {
        let _ = am_pm;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.conversationalTwoDigits(amPM:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "conversationalTwoDigits(amPM:)")
    )]
    pub fn conversational_two_digits(
        platform: Platform,
        am_pm: &DateFormatStyleSymbolHourAmpmStyle,
    ) -> DateFormatStyleSymbolHour {
        let _ = am_pm;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolHour {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Hour.AMPMStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Hour.AMPMStyle")
)]
pub struct DateFormatStyleSymbolHourAmpmStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolHourAmpmStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
