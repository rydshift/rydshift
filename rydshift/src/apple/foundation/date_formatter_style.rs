// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.DateFormatter.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.DateFormatter.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DateFormatterStyle(pub usize);

impl DateFormatterStyle {
    /// `Foundation.DateFormatter.Style.none`.
    pub const NONE: DateFormatterStyle = DateFormatterStyle(0);

    /// `Foundation.DateFormatter.Style.short`.
    pub const SHORT: DateFormatterStyle = DateFormatterStyle(1);

    /// `Foundation.DateFormatter.Style.medium`.
    pub const MEDIUM: DateFormatterStyle = DateFormatterStyle(2);

    /// `Foundation.DateFormatter.Style.long`.
    pub const LONG: DateFormatterStyle = DateFormatterStyle(3);

    /// `Foundation.DateFormatter.Style.full`.
    pub const FULL: DateFormatterStyle = DateFormatterStyle(4);
}

/// `Foundation.DateInterval`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.DateInterval"))]
pub struct DateInterval {
    pub(crate) absent: Absent,
}

impl Clone for DateInterval {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateInterval {
    /// `Foundation.DateInterval.start`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "start"))]
    pub fn start(&self) -> Date {
        match self.absent {}
    }

    /// Sets `Foundation.DateInterval.start`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "start", set))]
    pub fn set_start(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateInterval.end`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "end"))]
    pub fn end(&self) -> Date {
        match self.absent {}
    }

    /// Sets `Foundation.DateInterval.end`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "end", set))]
    pub fn set_end(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateInterval.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.DateInterval.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration", set))]
    pub fn set_duration(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateInterval.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DateInterval {
        platform.never()
    }

    /// `Foundation.DateInterval.init(start:end:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(start:end:)"))]
    pub fn with_start_end(platform: Platform, start: &Date, end: &Date) -> DateInterval {
        let _ = (start, end);
        platform.never()
    }

    /// `Foundation.DateInterval.init(start:duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(start:duration:)"))]
    pub fn with_start_duration(platform: Platform, start: &Date, duration: f64) -> DateInterval {
        let _ = (start, duration);
        platform.never()
    }

    /// `Foundation.DateInterval.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, date_interval: &DateInterval) -> ComparisonResult {
        let _ = date_interval;
        match self.absent {}
    }
}

impl DateInterval {
    /// `Foundation.DateInterval.intersects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersects(_:)"))]
    pub fn intersects(&self, date_interval: &DateInterval) -> bool {
        let _ = date_interval;
        match self.absent {}
    }

    /// `Foundation.DateInterval.intersection(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(with:)"))]
    pub fn intersection(&self, date_interval: &DateInterval) -> Option<DateInterval> {
        let _ = date_interval;
        match self.absent {}
    }

    /// `Foundation.DateInterval.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.DateInterval.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.DateInterval.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.DateInterval.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.Date.IntervalFormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.IntervalFormatStyle")
)]
pub struct DateIntervalFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for DateIntervalFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
