// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateComponents {
    /// `Foundation.DateComponents.isValidDate(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isValidDate(in:)"))]
    pub fn is_valid_date_in(&self, calendar: &Calendar) -> bool {
        let _ = calendar;
        match self.absent {}
    }

    /// `Foundation.DateComponents.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.DateComponents.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.DateComponents.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.Date.ComponentsFormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.ComponentsFormatStyle")
)]
pub struct DateComponentsFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateComponentsFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateComponentsFormatStyle {
    /// `Foundation.Date.ComponentsFormatStyle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> DateComponentsFormatStyleStyle {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ComponentsFormatStyle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: &DateComponentsFormatStyleStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ComponentsFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ComponentsFormatStyle.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&mut self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ComponentsFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ComponentsFormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ComponentsFormatStyle.isPositive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPositive"))]
    pub fn is_positive(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.Date.ComponentsFormatStyle.isPositive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPositive", set))]
    pub fn set_is_positive(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Date.ComponentsFormatStyle.calendar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "calendar(_:)"))]
    pub fn calendar_calendar(&self, calendar: &Calendar) -> DateComponentsFormatStyle {
        let _ = calendar;
        match self.absent {}
    }

    /// `Foundation.Date.ComponentsFormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DateComponentsFormatStyle {
        let _ = locale;
        match self.absent {}
    }
}

impl DateComponentsFormatStyle {
    /// `Foundation.Date.ComponentsFormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.ComponentsFormatStyle.Field`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.ComponentsFormatStyle.Field")
)]
pub struct DateComponentsFormatStyleField {
    pub(crate) absent: Absent,
}

impl Clone for DateComponentsFormatStyleField {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateComponentsFormatStyleField {
    /// `Foundation.Date.ComponentsFormatStyle.Field.year`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "year"))]
    pub fn year(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.month`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "month"))]
    pub fn month(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.week`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "week"))]
    pub fn week(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.day`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "day"))]
    pub fn day(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.hour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hour"))]
    pub fn hour(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.minute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "minute"))]
    pub fn minute(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.second`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "second"))]
    pub fn second(platform: Platform) -> DateComponentsFormatStyleField {
        platform.never()
    }

    /// `Foundation.Date.ComponentsFormatStyle.Field.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.ComponentsFormatStyle.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.ComponentsFormatStyle.Style")
)]
pub struct DateComponentsFormatStyleStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateComponentsFormatStyleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
