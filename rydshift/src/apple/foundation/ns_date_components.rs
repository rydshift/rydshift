// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSDateComponents`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSDateComponents"))]
pub struct NsDateComponents {
    pub(crate) absent: Absent,
}

impl Clone for NsDateComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDateComponents {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDateComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDateComponents> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDateComponents) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDateComponents {
    /// `Foundation.NSDateComponents.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.era`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "era"))]
    pub fn era(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.era`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "era", set))]
    pub fn set_era(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.year`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "year"))]
    pub fn year(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.year`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "year", set))]
    pub fn set_year(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.month`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "month"))]
    pub fn month(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.month`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "month", set))]
    pub fn set_month(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDateComponents {
    /// `Foundation.NSDateComponents.day`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "day"))]
    pub fn day(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.day`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "day", set))]
    pub fn set_day(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.hour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hour"))]
    pub fn hour(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.hour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hour", set))]
    pub fn set_hour(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.minute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minute"))]
    pub fn minute(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.minute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minute", set))]
    pub fn set_minute(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.second`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "second"))]
    pub fn second(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.second`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "second", set))]
    pub fn set_second(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSDateComponents.nanosecond`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nanosecond"))]
    pub fn nanosecond(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSDateComponents.nanosecond`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nanosecond", set))]
    pub fn set_nanosecond(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}
