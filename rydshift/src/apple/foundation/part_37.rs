// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStyleSymbol {
    /// `Foundation.Date.FormatStyle.Symbol.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle.Symbol.CyclicYear`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.CyclicYear")
)]
pub struct DateFormatStyleSymbolCyclicYear {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolCyclicYear {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolCyclicYear {
    /// `Foundation.Date.FormatStyle.Symbol.CyclicYear.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.CyclicYear.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleSymbolCyclicYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.CyclicYear.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateFormatStyleSymbolCyclicYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.CyclicYear.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateFormatStyleSymbolCyclicYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.CyclicYear.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolCyclicYear {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Day`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Day")
)]
pub struct DateFormatStyleSymbolDay {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolDay {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
