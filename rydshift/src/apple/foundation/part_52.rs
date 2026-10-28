// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateRelativeFormatStyle {
    /// `Foundation.Date.RelativeFormatStyle.init(presentation:unitsStyle:locale:calendar:capitalizationContext:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(presentation:unitsStyle:locale:calendar:capitalizationContext:)"
        )
    )]
    pub fn with_presentation_units_style_locale_calendar_capitalization_context(
        platform: Platform,
        presentation: &DateRelativeFormatStylePresentation,
        units_style: &DateRelativeFormatStyleUnitsStyle,
        locale: &Locale,
        calendar: &Calendar,
        capitalization_context: &FormatStyleCapitalizationContext,
    ) -> DateRelativeFormatStyle {
        let _ = (
            presentation,
            units_style,
            locale,
            calendar,
            capitalization_context,
        );
        platform.never()
    }

    /// `Foundation.Date.RelativeFormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, dest_date: &Date) -> String {
        let _ = dest_date;
        match self.absent {}
    }

    /// `Foundation.Date.RelativeFormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DateRelativeFormatStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Date.RelativeFormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.RelativeFormatStyle.Presentation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.RelativeFormatStyle.Presentation")
)]
pub struct DateRelativeFormatStylePresentation {
    pub(crate) absent: Absent,
}

impl Clone for DateRelativeFormatStylePresentation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateRelativeFormatStylePresentation {
    /// `Foundation.Date.RelativeFormatStyle.Presentation.numeric`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "numeric"))]
    pub fn numeric(platform: Platform) -> DateRelativeFormatStylePresentation {
        platform.never()
    }

    /// `Foundation.Date.RelativeFormatStyle.Presentation.named`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "named"))]
    pub fn named(platform: Platform) -> DateRelativeFormatStylePresentation {
        platform.never()
    }

    /// `Foundation.Date.RelativeFormatStyle.Presentation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.RelativeFormatStyle.UnitsStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.RelativeFormatStyle.UnitsStyle")
)]
pub struct DateRelativeFormatStyleUnitsStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateRelativeFormatStyleUnitsStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateRelativeFormatStyleUnitsStyle {
    /// `Foundation.Date.RelativeFormatStyle.UnitsStyle.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateRelativeFormatStyleUnitsStyle {
        platform.never()
    }

    /// `Foundation.Date.RelativeFormatStyle.UnitsStyle.spellOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spellOut"))]
    pub fn spell_out(platform: Platform) -> DateRelativeFormatStyleUnitsStyle {
        platform.never()
    }

    /// `Foundation.Date.RelativeFormatStyle.UnitsStyle.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateRelativeFormatStyleUnitsStyle {
        platform.never()
    }

    /// `Foundation.Date.RelativeFormatStyle.UnitsStyle.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateRelativeFormatStyleUnitsStyle {
        platform.never()
    }

    /// `Foundation.Date.RelativeFormatStyle.UnitsStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.VerbatimFormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.VerbatimFormatStyle")
)]
pub struct DateVerbatimFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateVerbatimFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateVerbatimFormatStyle {
    /// `Foundation.Date.VerbatimFormatStyle.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `Foundation.Date.VerbatimFormatStyle.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `Foundation.Date.VerbatimFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.Date.VerbatimFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.init(format:locale:timeZone:calendar:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(format:locale:timeZone:calendar:)")
    )]
    pub fn with_format_locale_time_zone_calendar(
        platform: Platform,
        format: &DateFormatString,
        locale: Option<&Locale>,
        time_zone: &TimeZone,
        calendar: &Calendar,
    ) -> DateVerbatimFormatStyle {
        let _ = (format, locale, time_zone, calendar);
        platform.never()
    }

    /// `Foundation.Date.VerbatimFormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Date) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DateVerbatimFormatStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Date.VerbatimFormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
