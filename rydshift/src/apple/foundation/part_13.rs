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

/// `Foundation.DateComponentsFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.DateComponentsFormatter")
)]
pub struct DateComponentsFormatter {
    pub(crate) absent: Absent,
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
