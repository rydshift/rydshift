// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStyleSymbolDay {
    /// `Foundation.Date.FormatStyle.Symbol.Day.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Day.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolDay {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Day.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolDay {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Day.ordinalOfDayInMonth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ordinalOfDayInMonth")
    )]
    pub fn ordinal_of_day_in_month(platform: Platform) -> DateFormatStyleSymbolDay {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Day.julianModified(minimumLength:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "julianModified(minimumLength:)")
    )]
    pub fn julian_modified(platform: Platform, minimum_length: isize) -> DateFormatStyleSymbolDay {
        let _ = minimum_length;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Day.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolDay {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.DayOfYear`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.DayOfYear")
)]
pub struct DateFormatStyleSymbolDayOfYear {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolDayOfYear {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolDayOfYear {
    /// `Foundation.Date.FormatStyle.Symbol.DayOfYear.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.DayOfYear.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolDayOfYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.DayOfYear.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolDayOfYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.DayOfYear.threeDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "threeDigits"))]
    pub fn three_digits(platform: Platform) -> DateFormatStyleSymbolDayOfYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.DayOfYear.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolDayOfYear {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.DayPeriod`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.DayPeriod")
)]
pub struct DateFormatStyleSymbolDayPeriod {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolDayPeriod {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
