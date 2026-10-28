// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl DateFormatter {
    /// `Foundation.DateFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext"))]
    pub fn formatting_context(&self) -> FormatterContext {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext", set))]
    pub fn set_formatting_context(&self, value: FormatterContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string(&self, date: &Date) -> String {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.date(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(from:)"))]
    pub fn date(&self, string: &str) -> Option<Date> {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.localizedString(from:dateStyle:timeStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedString(from:dateStyle:timeStyle:)")
    )]
    pub fn localized_string(
        platform: Platform,
        date: &Date,
        dstyle: DateFormatterStyle,
        tstyle: DateFormatterStyle,
    ) -> String {
        let _ = (date, dstyle, tstyle);
        platform.never()
    }

    /// `Foundation.DateFormatter.dateFormat(fromTemplate:options:locale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "dateFormat(fromTemplate:options:locale:)")
    )]
    pub fn date_format_from_template_options_locale(
        platform: Platform,
        tmplate: &str,
        opts: isize,
        locale: Option<&Locale>,
    ) -> Option<String> {
        let _ = (tmplate, opts, locale);
        platform.never()
    }

    /// `Foundation.DateFormatter.defaultFormatterBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultFormatterBehavior")
    )]
    pub fn default_formatter_behavior(platform: Platform) -> DateFormatterBehavior {
        platform.never()
    }

    /// Sets `Foundation.DateFormatter.defaultFormatterBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultFormatterBehavior", set)
    )]
    pub fn set_default_formatter_behavior(platform: Platform, value: DateFormatterBehavior) {
        let _ = value;
        platform.never()
    }

    /// `Foundation.DateFormatter.setLocalizedDateFormatFromTemplate(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setLocalizedDateFormatFromTemplate(_:)")
    )]
    pub fn set_localized_date_format_from_template(&self, date_format_template: &str) {
        let _ = date_format_template;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.dateFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateFormat"))]
    pub fn date_format(&self) -> Option<String> {
        match self.absent {}
    }
}
