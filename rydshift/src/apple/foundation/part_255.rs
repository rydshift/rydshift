// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl OperationQueueSchedulerTimeType {
    /// `Foundation.OperationQueue.SchedulerTimeType.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date"))]
    pub fn date(&self) -> Date {
        match self.absent {}
    }

    /// Sets `Foundation.OperationQueue.SchedulerTimeType.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date", set))]
    pub fn set_date(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, date: &Date) -> OperationQueueSchedulerTimeType {
        let _ = date;
        platform.never()
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.distance(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(to:)"))]
    pub fn distance(
        &self,
        other: &OperationQueueSchedulerTimeType,
    ) -> OperationQueueSchedulerTimeTypeStride {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.advanced(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advanced(by:)"))]
    pub fn advanced(
        &self,
        n: &OperationQueueSchedulerTimeTypeStride,
    ) -> OperationQueueSchedulerTimeType {
        let _ = n;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.OperationQueue.SchedulerTimeType.Stride`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.OperationQueue.SchedulerTimeType.Stride")
)]
pub struct OperationQueueSchedulerTimeTypeStride {
    pub(crate) absent: Absent,
}

impl Clone for OperationQueueSchedulerTimeTypeStride {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OperationQueueSchedulerTimeTypeStride {
    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.OperationQueue.SchedulerTimeType.Stride.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude", set))]
    pub fn set_magnitude(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.timeInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeInterval"))]
    pub fn time_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.init(integerLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(integerLiteral:)"))]
    pub fn with_integer_literal(
        platform: Platform,
        value: f64,
    ) -> OperationQueueSchedulerTimeTypeStride {
        let _ = value;
        platform.never()
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.init(floatLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(floatLiteral:)"))]
    pub fn with_float_literal(
        platform: Platform,
        value: f64,
    ) -> OperationQueueSchedulerTimeTypeStride {
        let _ = value;
        platform.never()
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, time_interval: f64) -> OperationQueueSchedulerTimeTypeStride {
        let _ = time_interval;
        platform.never()
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.seconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "seconds(_:)"))]
    pub fn seconds_isize(platform: Platform, s: isize) -> OperationQueueSchedulerTimeTypeStride {
        let _ = s;
        platform.never()
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.seconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "seconds(_:)"))]
    pub fn seconds_f64(platform: Platform, s: f64) -> OperationQueueSchedulerTimeTypeStride {
        let _ = s;
        platform.never()
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.milliseconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "milliseconds(_:)"))]
    pub fn milliseconds(platform: Platform, ms: isize) -> OperationQueueSchedulerTimeTypeStride {
        let _ = ms;
        platform.never()
    }

    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.microseconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "microseconds(_:)"))]
    pub fn microseconds(platform: Platform, us: isize) -> OperationQueueSchedulerTimeTypeStride {
        let _ = us;
        platform.never()
    }
}

impl OperationQueueSchedulerTimeTypeStride {
    /// `Foundation.OperationQueue.SchedulerTimeType.Stride.nanoseconds(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "nanoseconds(_:)"))]
    pub fn nanoseconds(platform: Platform, ns: isize) -> OperationQueueSchedulerTimeTypeStride {
        let _ = ns;
        platform.never()
    }
}

/// `Foundation.OutputStream`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.OutputStream"))]
pub struct OutputStream {
    pub(crate) absent: Absent,
}

impl Clone for OutputStream {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OutputStream {
    /// The value as a `Foundation.Stream`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_stream(&self) -> Stream {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.OutputStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<OutputStream> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &OutputStream) -> bool {
        let _ = other;
        match self.absent {}
    }
}
