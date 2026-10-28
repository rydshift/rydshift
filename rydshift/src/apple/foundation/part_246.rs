// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl OutputStream {
    /// `Foundation.OutputStream.hasSpaceAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasSpaceAvailable"))]
    pub fn has_space_available(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.OutputStream.init(url:append:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:append:)"))]
    pub fn with_url_append(
        platform: Platform,
        url: &Url,
        should_append: bool,
    ) -> Option<OutputStream> {
        let _ = (url, should_append);
        platform.never()
    }

    /// `Foundation.OutputStream.init(toFileAtPath:append:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(toFileAtPath:append:)"))]
    pub fn with_to_file_at_path_append(
        platform: Platform,
        path: &str,
        should_append: bool,
    ) -> Option<OutputStream> {
        let _ = (path, should_append);
        platform.never()
    }

    /// `Foundation.OutputStream.toMemory()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "toMemory()"))]
    pub fn to_memory(platform: Platform) -> OutputStream {
        platform.never()
    }

    /// `Foundation.OutputStream.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> OutputStream {
        platform.never()
    }
}

/// `Foundation.PersonNameComponents`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PersonNameComponents")
)]
pub struct PersonNameComponents {
    pub(crate) absent: Absent,
}

impl Clone for PersonNameComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
