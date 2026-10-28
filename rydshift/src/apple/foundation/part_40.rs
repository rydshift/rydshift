// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStyleSymbolMonth {
    /// `Foundation.Date.FormatStyle.Symbol.Month.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Month.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Month.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Month.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleSymbolMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Month.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateFormatStyleSymbolMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Month.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateFormatStyleSymbolMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Month.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolMonth {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Quarter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Quarter")
)]
pub struct DateFormatStyleSymbolQuarter {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolQuarter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolQuarter {
    /// `Foundation.Date.FormatStyle.Symbol.Quarter.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Quarter.oneDigit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oneDigit"))]
    pub fn one_digit(platform: Platform) -> DateFormatStyleSymbolQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Quarter.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Quarter.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleSymbolQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Quarter.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateFormatStyleSymbolQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Quarter.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateFormatStyleSymbolQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Quarter.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolQuarter {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Second`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Second")
)]
pub struct DateFormatStyleSymbolSecond {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolSecond {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolSecond {
    /// `Foundation.Date.FormatStyle.Symbol.Second.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Second.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolSecond {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Second.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolSecond {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Second.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolSecond {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.SecondFraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.SecondFraction")
)]
pub struct DateFormatStyleSymbolSecondFraction {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolSecondFraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolSecondFraction {
    /// `Foundation.Date.FormatStyle.Symbol.SecondFraction.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.SecondFraction.fractional(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fractional(_:)"))]
    pub fn fractional(platform: Platform, val: isize) -> DateFormatStyleSymbolSecondFraction {
        let _ = val;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.SecondFraction.milliseconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "milliseconds(_:)"))]
    pub fn milliseconds(platform: Platform, val: isize) -> DateFormatStyleSymbolSecondFraction {
        let _ = val;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.SecondFraction.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolSecondFraction {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.StandaloneMonth`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.StandaloneMonth")
)]
pub struct DateFormatStyleSymbolStandaloneMonth {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolStandaloneMonth {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
