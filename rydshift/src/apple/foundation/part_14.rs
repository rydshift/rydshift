// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateComponentsFormatter {
    /// `Foundation.DateComponentsFormatter.string(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(for:)"))]
    pub fn string_for(&self, obj: Option<&NsObject>) -> Option<String> {
        let _ = obj;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string_from_date_components(&self, components: &DateComponents) -> Option<String> {
        let _ = components;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.string(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:to:)"))]
    pub fn string_from_to(&self, start_date: &Date, end_date: &Date) -> Option<String> {
        let _ = (start_date, end_date);
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string_from_f64(&self, ti: f64) -> Option<String> {
        let _ = ti;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.localizedString(from:unitsStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedString(from:unitsStyle:)")
    )]
    pub fn localized_string(
        platform: Platform,
        components: &DateComponents,
        units_style: DateComponentsFormatterUnitsStyle,
    ) -> Option<String> {
        let _ = (components, units_style);
        platform.never()
    }

    /// `Foundation.DateComponentsFormatter.unitsStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsStyle"))]
    pub fn units_style(&self) -> DateComponentsFormatterUnitsStyle {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.unitsStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsStyle", set))]
    pub fn set_units_style(&self, value: DateComponentsFormatterUnitsStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.allowedUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedUnits"))]
    pub fn allowed_units(&self) -> NsCalendarUnit {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.allowedUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedUnits", set))]
    pub fn set_allowed_units(&self, value: NsCalendarUnit) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.zeroFormattingBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zeroFormattingBehavior"))]
    pub fn zero_formatting_behavior(&self) -> DateComponentsFormatterZeroFormattingBehavior {
        match self.absent {}
    }
}

impl DateComponentsFormatter {
    /// Sets `Foundation.DateComponentsFormatter.zeroFormattingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "zeroFormattingBehavior", set)
    )]
    pub fn set_zero_formatting_behavior(
        &self,
        value: DateComponentsFormatterZeroFormattingBehavior,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.referenceDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referenceDate"))]
    pub fn reference_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.referenceDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referenceDate", set))]
    pub fn set_reference_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.allowsFractionalUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFractionalUnits"))]
    pub fn allows_fractional_units(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.allowsFractionalUnits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsFractionalUnits", set)
    )]
    pub fn set_allows_fractional_units(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.maximumUnitCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumUnitCount"))]
    pub fn maximum_unit_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.maximumUnitCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumUnitCount", set))]
    pub fn set_maximum_unit_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.collapsesLargestUnit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapsesLargestUnit"))]
    pub fn collapses_largest_unit(&self) -> bool {
        match self.absent {}
    }
}

impl DateComponentsFormatter {
    /// Sets `Foundation.DateComponentsFormatter.collapsesLargestUnit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapsesLargestUnit", set))]
    pub fn set_collapses_largest_unit(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.includesApproximationPhrase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesApproximationPhrase")
    )]
    pub fn includes_approximation_phrase(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.includesApproximationPhrase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesApproximationPhrase", set)
    )]
    pub fn set_includes_approximation_phrase(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.includesTimeRemainingPhrase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesTimeRemainingPhrase")
    )]
    pub fn includes_time_remaining_phrase(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.includesTimeRemainingPhrase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesTimeRemainingPhrase", set)
    )]
    pub fn set_includes_time_remaining_phrase(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext"))]
    pub fn formatting_context(&self) -> FormatterContext {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponentsFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext", set))]
    pub fn set_formatting_context(&self, value: FormatterContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponentsFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<DateComponentsFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.DateComponentsFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DateComponentsFormatter {
        platform.never()
    }
}

/// `Foundation.DateComponentsFormatter.UnitsStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.DateComponentsFormatter.UnitsStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DateComponentsFormatterUnitsStyle(pub isize);
