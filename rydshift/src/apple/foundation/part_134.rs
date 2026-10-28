// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDate {
    /// `Foundation.NSDate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDate {
        platform.never()
    }

    /// `Foundation.NSDate.init(timeIntervalSinceReferenceDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(timeIntervalSinceReferenceDate:)")
    )]
    pub fn with_time_interval_since_reference_date(platform: Platform, ti: f64) -> NsDate {
        let _ = ti;
        platform.never()
    }

    /// `Foundation.NSDate.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDate> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDate.timeIntervalSince(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "timeIntervalSince(_:)"))]
    pub fn time_interval_since(&self, another_date: &Date) -> f64 {
        let _ = another_date;
        match self.absent {}
    }

    /// `Foundation.NSDate.timeIntervalSinceNow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeIntervalSinceNow"))]
    pub fn time_interval_since_now(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSDate.timeIntervalSince1970`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeIntervalSince1970"))]
    pub fn time_interval_since1970(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSDate.addingTimeInterval(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addingTimeInterval(_:)"))]
    pub fn adding_time_interval(&self, ti: f64) -> NsDate {
        let _ = ti;
        match self.absent {}
    }

    /// `Foundation.NSDate.earlierDate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "earlierDate(_:)"))]
    pub fn earlier_date(&self, another_date: &Date) -> Date {
        let _ = another_date;
        match self.absent {}
    }

    /// `Foundation.NSDate.laterDate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "laterDate(_:)"))]
    pub fn later_date(&self, another_date: &Date) -> Date {
        let _ = another_date;
        match self.absent {}
    }

    /// `Foundation.NSDate.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other: &Date) -> ComparisonResult {
        let _ = other;
        match self.absent {}
    }
}

impl NsDate {
    /// `Foundation.NSDate.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, other_date: &Date) -> bool {
        let _ = other_date;
        match self.absent {}
    }

    /// `Foundation.NSDate.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSDate.description(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(with:)"))]
    pub fn description_with(&self, locale: Option<&NsObject>) -> String {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.NSDate.distantFuture`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "distantFuture"))]
    pub fn distant_future(platform: Platform) -> Date {
        platform.never()
    }

    /// `Foundation.NSDate.distantPast`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "distantPast"))]
    pub fn distant_past(platform: Platform) -> Date {
        platform.never()
    }

    /// `Foundation.NSDate.now`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "now"))]
    pub fn now(platform: Platform) -> Date {
        platform.never()
    }

    /// `Foundation.NSDate.init(timeIntervalSinceNow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeIntervalSinceNow:)"))]
    pub fn with_time_interval_since_now(platform: Platform, secs: f64) -> NsDate {
        let _ = secs;
        platform.never()
    }

    /// `Foundation.NSDate.init(timeIntervalSince1970:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeIntervalSince1970:)"))]
    pub fn with_time_interval_since1970(platform: Platform, secs: f64) -> NsDate {
        let _ = secs;
        platform.never()
    }

    /// `Foundation.NSDate.init(timeInterval:since:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeInterval:since:)"))]
    pub fn with_time_interval_since(
        platform: Platform,
        secs_to_be_added: f64,
        date: &Date,
    ) -> NsDate {
        let _ = (secs_to_be_added, date);
        platform.never()
    }

    /// `Foundation.NSDate.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsDate {
    /// `Foundation.NSDate.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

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
