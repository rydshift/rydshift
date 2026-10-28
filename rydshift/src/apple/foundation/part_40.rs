// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl DateFormatStyleSymbolStandaloneMonth {
    /// `Foundation.Date.FormatStyle.Symbol.StandaloneMonth.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneMonth.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolStandaloneMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneMonth.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolStandaloneMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneMonth.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleSymbolStandaloneMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneMonth.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateFormatStyleSymbolStandaloneMonth {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneMonth.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateFormatStyleSymbolStandaloneMonth {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.StandaloneQuarter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.StandaloneQuarter")
)]
pub struct DateFormatStyleSymbolStandaloneQuarter {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolStandaloneQuarter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolStandaloneQuarter {
    /// `Foundation.Date.FormatStyle.Symbol.StandaloneQuarter.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneQuarter.oneDigit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oneDigit"))]
    pub fn one_digit(platform: Platform) -> DateFormatStyleSymbolStandaloneQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneQuarter.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolStandaloneQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneQuarter.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleSymbolStandaloneQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneQuarter.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateFormatStyleSymbolStandaloneQuarter {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.StandaloneQuarter.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateFormatStyleSymbolStandaloneQuarter {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.StandaloneWeekday`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.StandaloneWeekday")
)]
pub struct DateFormatStyleSymbolStandaloneWeekday {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolStandaloneWeekday {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
