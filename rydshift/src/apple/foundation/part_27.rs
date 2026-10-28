// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Date {
    /// `Foundation.Date.timeIntervalSinceNow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeIntervalSinceNow"))]
    pub fn time_interval_since_now(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.Date.timeIntervalSince1970`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeIntervalSince1970"))]
    pub fn time_interval_since1970(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.Date.addingTimeInterval(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addingTimeInterval(_:)"))]
    pub fn adding_time_interval(&self, time_interval: f64) -> Date {
        let _ = time_interval;
        match self.absent {}
    }

    /// `Foundation.Date.addTimeInterval(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTimeInterval(_:)"))]
    pub fn add_time_interval(&mut self, time_interval: f64) {
        let _ = time_interval;
        match self.absent {}
    }

    /// `Foundation.Date.distantFuture`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "distantFuture"))]
    pub fn distant_future(platform: Platform) -> Date {
        platform.never()
    }

    /// `Foundation.Date.distantPast`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "distantPast"))]
    pub fn distant_past(platform: Platform) -> Date {
        platform.never()
    }

    /// `Foundation.Date.now`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "now"))]
    pub fn now(platform: Platform) -> Date {
        platform.never()
    }

    /// `Foundation.Date.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other: &Date) -> ComparisonResult {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.Date.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

impl Date {
    /// `Foundation.Date.distance(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(to:)"))]
    pub fn distance(&self, other: &Date) -> f64 {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.Date.advanced(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advanced(by:)"))]
    pub fn advanced(&self, n: f64) -> Date {
        let _ = n;
        match self.absent {}
    }

    /// `Foundation.Date.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Date.description(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(with:)"))]
    pub fn description_with(&self, locale: Option<&Locale>) -> String {
        let _ = locale;
        match self.absent {}
    }
}

/// `Foundation.Date.AnchoredRelativeFormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.AnchoredRelativeFormatStyle")
)]
pub struct DateAnchoredRelativeFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateAnchoredRelativeFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
