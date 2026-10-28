// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl DateFormatter {
    /// Sets `Foundation.DateFormatter.dateFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateFormat", set))]
    pub fn set_date_format(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.dateStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateStyle"))]
    pub fn date_style(&self) -> DateFormatterStyle {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.dateStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateStyle", set))]
    pub fn set_date_style(&self, value: DateFormatterStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.timeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeStyle"))]
    pub fn time_style(&self) -> DateFormatterStyle {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.timeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeStyle", set))]
    pub fn set_time_style(&self, value: DateFormatterStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.generatesCalendarDates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "generatesCalendarDates"))]
    pub fn generates_calendar_dates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateFormatter.generatesCalendarDates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "generatesCalendarDates", set)
    )]
    pub fn set_generates_calendar_dates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateFormatter.formatterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatterBehavior"))]
    pub fn formatter_behavior(&self) -> DateFormatterBehavior {
        match self.absent {}
    }
}
