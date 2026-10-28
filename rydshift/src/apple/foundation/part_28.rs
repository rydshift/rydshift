// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateAnchoredRelativeFormatStyle {
    /// `Foundation.Date.AnchoredRelativeFormatStyle.anchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchor"))]
    pub fn anchor(&self) -> Date {
        match self.absent {}
    }

    /// Sets `Foundation.Date.AnchoredRelativeFormatStyle.anchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchor", set))]
    pub fn set_anchor(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.presentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentation"))]
    pub fn presentation(&self) -> DateRelativeFormatStylePresentation {
        match self.absent {}
    }

    /// Sets `Foundation.Date.AnchoredRelativeFormatStyle.presentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentation", set))]
    pub fn set_presentation(&mut self, value: &DateRelativeFormatStylePresentation) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.unitsStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsStyle"))]
    pub fn units_style(&self) -> DateRelativeFormatStyleUnitsStyle {
        match self.absent {}
    }

    /// Sets `Foundation.Date.AnchoredRelativeFormatStyle.unitsStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsStyle", set))]
    pub fn set_units_style(&mut self, value: &DateRelativeFormatStyleUnitsStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.capitalizationContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capitalizationContext"))]
    pub fn capitalization_context(&self) -> FormatStyleCapitalizationContext {
        match self.absent {}
    }

    /// Sets `Foundation.Date.AnchoredRelativeFormatStyle.capitalizationContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "capitalizationContext", set)
    )]
    pub fn set_capitalization_context(&mut self, value: &FormatStyleCapitalizationContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.AnchoredRelativeFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.Date.AnchoredRelativeFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }
}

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
