// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStyleSymbolHourAmpmStyle {
    /// `Foundation.Date.FormatStyle.Symbol.Hour.AMPMStyle.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolHourAmpmStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.AMPMStyle.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateFormatStyleSymbolHourAmpmStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.AMPMStyle.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateFormatStyleSymbolHourAmpmStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.AMPMStyle.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateFormatStyleSymbolHourAmpmStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Hour.AMPMStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Minute`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Minute")
)]
pub struct DateFormatStyleSymbolMinute {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolMinute {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolMinute {
    /// `Foundation.Date.FormatStyle.Symbol.Minute.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.Minute.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolMinute {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Minute.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolMinute {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.Minute.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolMinute {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.Month`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.Month")
)]
pub struct DateFormatStyleSymbolMonth {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolMonth {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
