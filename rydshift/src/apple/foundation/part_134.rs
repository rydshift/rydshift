// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDateComponents {
    /// `Foundation.NSDateComponents.weekday`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekday"))]
    pub fn weekday(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.weekday`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekday", set))]
    pub fn set_weekday(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.weekdayOrdinal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekdayOrdinal"))]
    pub fn weekday_ordinal(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.weekdayOrdinal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekdayOrdinal", set))]
    pub fn set_weekday_ordinal(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.quarter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "quarter"))]
    pub fn quarter(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.quarter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "quarter", set))]
    pub fn set_quarter(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.weekOfMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekOfMonth"))]
    pub fn week_of_month(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.weekOfMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekOfMonth", set))]
    pub fn set_week_of_month(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.weekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekOfYear"))]
    pub fn week_of_year(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.weekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "weekOfYear", set))]
    pub fn set_week_of_year(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDateComponents {
    /// `Foundation.NSDateComponents.yearForWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yearForWeekOfYear"))]
    pub fn year_for_week_of_year(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.yearForWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yearForWeekOfYear", set))]
    pub fn set_year_for_week_of_year(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.dayOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dayOfYear"))]
    pub fn day_of_year(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.dayOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dayOfYear", set))]
    pub fn set_day_of_year(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.isLeapMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeapMonth"))]
    pub fn is_leap_month(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.isLeapMonth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeapMonth", set))]
    pub fn set_is_leap_month(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.isRepeatedDay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isRepeatedDay",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn is_repeated_day(&self, since: Since26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.isRepeatedDay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isRepeatedDay",
            set,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_is_repeated_day(&self, since: Since26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date"))]
    pub fn date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.setValue(_:forComponent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forComponent:)"))]
    pub fn set_value(&self, value: isize, unit: NsCalendarUnit) {
        let _ = (value, unit);
        match self.absent {}
    }
}

impl NsDateComponents {
    /// `Foundation.NSDateComponents.value(forComponent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(forComponent:)"))]
    pub fn value(&self, unit: NsCalendarUnit) -> isize {
        let _ = unit;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.isValidDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isValidDate"))]
    pub fn is_valid_date(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.isValidDate(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isValidDate(in:)"))]
    pub fn is_valid_date_in(&self, calendar: &Calendar) -> bool {
        let _ = calendar;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDateComponents> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDateComponents.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDateComponents {
        platform.never()
    }
}

/// `Foundation.NSDateInterval`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSDateInterval"))]
pub struct NsDateInterval {
    pub(crate) absent: Absent,
}

impl Clone for NsDateInterval {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDateInterval {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDateInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDateInterval> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDateInterval) -> bool {
        let _ = other;
        match self.absent {}
    }
}
