// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl DateFormatStyleSymbolYear {
    /// `Foundation.Date.FormatStyle.Symbol.Year.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Year.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Year.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Year.padded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "padded(_:)"))]
    pub fn padded(platform: Platform, length: isize) -> DateFormatStyleSymbolYear {
        let _ = length;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Year.relatedGregorian(minimumLength:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "relatedGregorian(minimumLength:)")
    )]
    pub fn related_gregorian(
        platform: Platform,
        minimum_length: isize,
    ) -> DateFormatStyleSymbolYear {
        let _ = minimum_length;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Year.extended(minimumLength:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "extended(minimumLength:)")
    )]
    pub fn extended(platform: Platform, minimum_length: isize) -> DateFormatStyleSymbolYear {
        let _ = minimum_length;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Year.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolYear {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.YearForWeekOfYear`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.YearForWeekOfYear")
)]
pub struct DateFormatStyleSymbolYearForWeekOfYear {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolYearForWeekOfYear {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
