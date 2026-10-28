// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateAnchoredRelativeFormatStyle {
    /// `Foundation.Date.AnchoredRelativeFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `Foundation.Date.AnchoredRelativeFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.init(anchor:presentation:unitsStyle:locale:calendar:capitalizationContext:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(anchor:presentation:unitsStyle:locale:calendar:capitalizationContext:)"
        )
    )]
    pub fn with_anchor_presentation_units_style_locale_calendar_capitalization_context(
        platform: Platform,
        anchor: &Date,
        presentation: &DateRelativeFormatStylePresentation,
        units_style: &DateRelativeFormatStyleUnitsStyle,
        locale: &Locale,
        calendar: &Calendar,
        capitalization_context: &FormatStyleCapitalizationContext,
    ) -> DateAnchoredRelativeFormatStyle {
        let _ = (
            anchor,
            presentation,
            units_style,
            locale,
            calendar,
            capitalization_context,
        );
        platform.never()
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, input: &Date) -> String {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DateAnchoredRelativeFormatStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.input(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(before:)"))]
    pub fn input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.input(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(after:)"))]
    pub fn input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }
}

/// `Foundation.DateComponents`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.DateComponents")
)]
pub struct DateComponents {
    pub(crate) absent: Absent,
}

impl Clone for DateComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateComponents {
    /// `Foundation.DateComponents.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponents.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponents.era`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "era"))]
    pub fn era(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.era`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "era", set))]
    pub fn set_era(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponents.year`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "year"))]
    pub fn year(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.year`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "year", set))]
    pub fn set_year(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponents.month`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "month"))]
    pub fn month(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.month`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "month", set))]
    pub fn set_month(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }
}
