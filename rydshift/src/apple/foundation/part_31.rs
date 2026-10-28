// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateComponentsFormatStyleStyle {
    /// `Foundation.Date.ComponentsFormatStyle.Style.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide"))]
    pub fn wide(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.abbreviated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abbreviated"))]
    pub fn abbreviated(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.condensedAbbreviated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "condensedAbbreviated")
    )]
    pub fn condensed_abbreviated(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.spellOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spellOut"))]
    pub fn spell_out(platform: Platform) -> DateComponentsFormatStyleStyle {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Style.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.DateComponentsFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.DateComponentsFormatter")
)]
pub struct DateComponentsFormatter {
    absent: Absent,
}

impl Clone for DateComponentsFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateComponentsFormatter {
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

    /// The value, where `object` is a `Foundation.DateComponentsFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<DateComponentsFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &DateComponentsFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl DateComponentsFormatter {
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
}
