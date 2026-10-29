// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.RunLoop.SchedulerTimeType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.RunLoop.SchedulerTimeType")
)]
pub struct RunLoopSchedulerTimeType {
    pub(crate) absent: Absent,
}

impl Clone for RunLoopSchedulerTimeType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RunLoopSchedulerTimeType {
    /// `Foundation.RunLoop.SchedulerTimeType.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date"))]
    pub fn date(&self) -> Date {
        match self.absent {}
    }

    /// Sets `Foundation.RunLoop.SchedulerTimeType.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date", set))]
    pub fn set_date(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.RunLoop.SchedulerTimeType.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, date: &Date) -> RunLoopSchedulerTimeType {
        let _ = date;
        platform.never()
    }

    /// `Foundation.RunLoop.SchedulerTimeType.distance(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(to:)"))]
    pub fn distance(&self, other: &RunLoopSchedulerTimeType) -> RunLoopSchedulerTimeTypeStride {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.RunLoop.SchedulerTimeType.advanced(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advanced(by:)"))]
    pub fn advanced(&self, n: &RunLoopSchedulerTimeTypeStride) -> RunLoopSchedulerTimeType {
        let _ = n;
        match self.absent {}
    }

    /// `Foundation.RunLoop.SchedulerTimeType.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.RunLoop.SchedulerTimeType.Stride`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.RunLoop.SchedulerTimeType.Stride")
)]
pub struct RunLoopSchedulerTimeTypeStride {
    pub(crate) absent: Absent,
}

impl Clone for RunLoopSchedulerTimeTypeStride {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RunLoopSchedulerTimeTypeStride {
    /// `Foundation.RunLoop.SchedulerTimeType.Stride.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.RunLoop.SchedulerTimeType.Stride.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude", set))]
    pub fn set_magnitude(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.RunLoop.SchedulerTimeType.Stride.timeInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeInterval"))]
    pub fn time_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.RunLoop.SchedulerTimeType.Stride.init(integerLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(integerLiteral:)"))]
    pub fn with_integer_literal(platform: Platform, value: f64) -> RunLoopSchedulerTimeTypeStride {
        let _ = value;
        platform.never()
    }

    /// `Foundation.RunLoop.SchedulerTimeType.Stride.init(floatLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(floatLiteral:)"))]
    pub fn with_float_literal(platform: Platform, value: f64) -> RunLoopSchedulerTimeTypeStride {
        let _ = value;
        platform.never()
    }

    /// `Foundation.RunLoop.SchedulerTimeType.Stride.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, time_interval: f64) -> RunLoopSchedulerTimeTypeStride {
        let _ = time_interval;
        platform.never()
    }

    /// `Foundation.RunLoop.SchedulerTimeType.Stride.seconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "seconds(_:)"))]
    pub fn seconds_isize(platform: Platform, s: isize) -> RunLoopSchedulerTimeTypeStride {
        let _ = s;
        platform.never()
    }

    /// `Foundation.RunLoop.SchedulerTimeType.Stride.seconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "seconds(_:)"))]
    pub fn seconds_f64(platform: Platform, s: f64) -> RunLoopSchedulerTimeTypeStride {
        let _ = s;
        platform.never()
    }

    /// `Foundation.RunLoop.SchedulerTimeType.Stride.milliseconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "milliseconds(_:)"))]
    pub fn milliseconds(platform: Platform, ms: isize) -> RunLoopSchedulerTimeTypeStride {
        let _ = ms;
        platform.never()
    }

    /// `Foundation.RunLoop.SchedulerTimeType.Stride.microseconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "microseconds(_:)"))]
    pub fn microseconds(platform: Platform, us: isize) -> RunLoopSchedulerTimeTypeStride {
        let _ = us;
        platform.never()
    }
}

impl RunLoopSchedulerTimeTypeStride {
    /// `Foundation.RunLoop.SchedulerTimeType.Stride.nanoseconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "nanoseconds(_:)"))]
    pub fn nanoseconds(platform: Platform, ns: isize) -> RunLoopSchedulerTimeTypeStride {
        let _ = ns;
        platform.never()
    }
}

/// `Foundation.Stream`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Stream"))]
pub struct Stream {
    pub(crate) absent: Absent,
}

impl Clone for Stream {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Stream {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Stream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Stream> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Stream) -> bool {
        let _ = other;
        match self.absent {}
    }
}
