// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStyleSymbolVerbatimHourClock {
    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.Clock.twelveHour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twelveHour"))]
    pub fn twelve_hour(platform: Platform) -> DateFormatStyleSymbolVerbatimHourClock {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.Clock.twentyFourHour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twentyFourHour"))]
    pub fn twenty_four_hour(platform: Platform) -> DateFormatStyleSymbolVerbatimHourClock {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.Clock.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle")
)]
pub struct DateFormatStyleSymbolVerbatimHourHourCycle {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolVerbatimHourHourCycle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolVerbatimHourHourCycle {
    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle.zeroBased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zeroBased"))]
    pub fn zero_based(platform: Platform) -> DateFormatStyleSymbolVerbatimHourHourCycle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle.oneBased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oneBased"))]
    pub fn one_based(platform: Platform) -> DateFormatStyleSymbolVerbatimHourHourCycle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Week`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Week")
)]
pub struct DateFormatStyleSymbolWeek {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolWeek {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolWeek {
    /// `Foundation.Date.FormatStyle.Symbol.Week.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Week.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolWeek {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Week.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolWeek {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Week.weekOfMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "weekOfMonth"))]
    pub fn week_of_month(platform: Platform) -> DateFormatStyleSymbolWeek {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Week.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolWeek {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Weekday`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Weekday")
)]
pub struct DateFormatStyleSymbolWeekday {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolWeekday {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolWeekday {
    /// `Foundation.Date.FormatStyle.Symbol.Weekday.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Weekday.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleSymbolWeekday {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Weekday.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateFormatStyleSymbolWeekday {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Weekday.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateFormatStyleSymbolWeekday {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Weekday.short`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "short"))]
    pub fn short(platform: Platform) -> DateFormatStyleSymbolWeekday {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Weekday.oneDigit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oneDigit"))]
    pub fn one_digit(platform: Platform) -> DateFormatStyleSymbolWeekday {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Weekday.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolWeekday {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Weekday.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolWeekday {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Year`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Year")
)]
pub struct DateFormatStyleSymbolYear {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolYear {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
