// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
