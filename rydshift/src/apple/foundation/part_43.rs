// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl DateFormatStyleSymbolYearForWeekOfYear {
    /// `Foundation.Date.FormatStyle.Symbol.YearForWeekOfYear.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.YearForWeekOfYear.defaultDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDigits"))]
    pub fn default_digits(platform: Platform) -> DateFormatStyleSymbolYearForWeekOfYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.YearForWeekOfYear.twoDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twoDigits"))]
    pub fn two_digits(platform: Platform) -> DateFormatStyleSymbolYearForWeekOfYear {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.YearForWeekOfYear.padded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "padded(_:)"))]
    pub fn padded(platform: Platform, length: isize) -> DateFormatStyleSymbolYearForWeekOfYear {
        let _ = length;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.YearForWeekOfYear.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolYearForWeekOfYear {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.TimeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.TimeStyle")
)]
pub struct DateFormatStyleTimeStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleTimeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleTimeStyle {
    /// `Foundation.Date.FormatStyle.TimeStyle.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleTimeStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.TimeStyle.shortened`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shortened"))]
    pub fn shortened(platform: Platform) -> DateFormatStyleTimeStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.TimeStyle.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> DateFormatStyleTimeStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.TimeStyle.complete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "complete"))]
    pub fn complete(platform: Platform) -> DateFormatStyleTimeStyle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.TimeStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.DateFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.DateFormatter"))]
pub struct DateFormatter {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.DateFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<DateFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &DateFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
