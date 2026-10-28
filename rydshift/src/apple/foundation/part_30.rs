// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateComponents {
    /// `Foundation.DateComponents.dayOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dayOfYear"))]
    pub fn day_of_year(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.dayOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dayOfYear", set))]
    pub fn set_day_of_year(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponents.yearForWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yearForWeekOfYear"))]
    pub fn year_for_week_of_year(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.yearForWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yearForWeekOfYear", set))]
    pub fn set_year_for_week_of_year(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponents.isLeapMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeapMonth"))]
    pub fn is_leap_month(&self) -> Option<bool> {
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.isLeapMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeapMonth", set))]
    pub fn set_is_leap_month(&mut self, value: Option<bool>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateComponents.isRepeatedDay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isRepeatedDay",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn is_repeated_day(&self, since: Since26_0) -> Option<bool> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `Foundation.DateComponents.isRepeatedDay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isRepeatedDay",
            set,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_is_repeated_day(&mut self, since: Since26_0, value: Option<bool>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `Foundation.DateComponents.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date"))]
    pub fn date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.DateComponents.isValidDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isValidDate"))]
    pub fn is_valid_date(&self) -> bool {
        match self.absent {}
    }
}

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
