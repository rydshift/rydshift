// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Date {
    /// `Foundation.Date.ISO8601Format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ISO8601Format(_:)"))]
    pub fn iso8601_format(&self, style: &DateIso8601FormatStyle) -> String {
        let _ = style;
        match self.absent {}
    }

    /// `Foundation.Date.formatted(date:time:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formatted(date:time:)"))]
    pub fn formatted_date_time(
        &self,
        date: &DateFormatStyleDateStyle,
        time: &DateFormatStyleTimeStyle,
    ) -> String {
        let _ = (date, time);
        match self.absent {}
    }

    /// `Foundation.Date.formatted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formatted()"))]
    pub fn formatted(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Date.timeIntervalBetween1970AndReferenceDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "timeIntervalBetween1970AndReferenceDate")
    )]
    pub fn time_interval_between1970_and_reference_date(platform: Platform) -> f64 {
        platform.never()
    }

    /// `Foundation.Date.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Date {
        platform.never()
    }

    /// `Foundation.Date.init(timeIntervalSinceNow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeIntervalSinceNow:)"))]
    pub fn with_time_interval_since_now(platform: Platform, time_interval_since_now: f64) -> Date {
        let _ = time_interval_since_now;
        platform.never()
    }

    /// `Foundation.Date.init(timeIntervalSince1970:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeIntervalSince1970:)"))]
    pub fn with_time_interval_since1970(platform: Platform, time_interval_since_1970: f64) -> Date {
        let _ = time_interval_since_1970;
        platform.never()
    }

    /// `Foundation.Date.init(timeInterval:since:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeInterval:since:)"))]
    pub fn with_time_interval_since(platform: Platform, time_interval: f64, date: &Date) -> Date {
        let _ = (time_interval, date);
        platform.never()
    }

    /// `Foundation.Date.init(timeIntervalSinceReferenceDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(timeIntervalSinceReferenceDate:)")
    )]
    pub fn with_time_interval_since_reference_date(platform: Platform, ti: f64) -> Date {
        let _ = ti;
        platform.never()
    }

    /// `Foundation.Date.timeIntervalSince(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "timeIntervalSince(_:)"))]
    pub fn time_interval_since(&self, date: &Date) -> f64 {
        let _ = date;
        match self.absent {}
    }
}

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
