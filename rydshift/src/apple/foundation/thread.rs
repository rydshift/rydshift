// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Thread`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Thread"))]
pub struct Thread {
    pub(crate) absent: Absent,
}

impl Clone for Thread {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Thread {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Thread`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Thread> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Thread) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Thread {
    /// `Foundation.Thread.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Thread {
        platform.never()
    }

    /// `Foundation.Thread.detachNewThread(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "detachNewThread(_:)", callback = "hopped")
    )]
    pub fn detach_new_thread(platform: Platform, block: Box<dyn FnMut()>) {
        let _ = block;
        platform.never()
    }

    /// `Foundation.Thread.isMultiThreaded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "isMultiThreaded()"))]
    pub fn is_multi_threaded(platform: Platform) -> bool {
        platform.never()
    }

    /// `Foundation.Thread.threadDictionary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "threadDictionary"))]
    pub fn thread_dictionary(&self) -> NsMutableDictionary {
        match self.absent {}
    }

    /// `Foundation.Thread.sleep(until:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "sleep(until:)"))]
    pub fn sleep_until(platform: Platform, date: &Date) {
        let _ = date;
        platform.never()
    }

    /// `Foundation.Thread.sleep(forTimeInterval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "sleep(forTimeInterval:)")
    )]
    pub fn sleep_for_time_interval(platform: Platform, ti: f64) {
        let _ = ti;
        platform.never()
    }

    /// `Foundation.Thread.exit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "exit()"))]
    pub fn exit(platform: Platform) {
        platform.never()
    }

    /// `Foundation.Thread.qualityOfService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "qualityOfService"))]
    pub fn quality_of_service(&self) -> QualityOfService {
        match self.absent {}
    }

    /// Sets `Foundation.Thread.qualityOfService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "qualityOfService", set))]
    pub fn set_quality_of_service(&self, value: QualityOfService) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Thread.callStackReturnAddresses`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "callStackReturnAddresses")
    )]
    pub fn call_stack_return_addresses(platform: Platform) -> Vec<NsNumber> {
        platform.never()
    }
}

impl Thread {
    /// `Foundation.Thread.callStackSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callStackSymbols"))]
    pub fn call_stack_symbols(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.Thread.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.Thread.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Thread.stackSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackSize"))]
    pub fn stack_size(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.Thread.stackSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackSize", set))]
    pub fn set_stack_size(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Thread.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Thread {
        platform.never()
    }

    /// `Foundation.Thread.init(block:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(block:)", callback = "hopped")
    )]
    pub fn with_block(platform: Platform, block: Box<dyn FnMut()>) -> Thread {
        let _ = block;
        platform.never()
    }

    /// `Foundation.Thread.isExecuting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExecuting"))]
    pub fn is_executing(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Thread.isFinished`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFinished"))]
    pub fn is_finished(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Thread.isCancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCancelled"))]
    pub fn is_cancelled(&self) -> bool {
        match self.absent {}
    }
}

impl Thread {
    /// `Foundation.Thread.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Foundation.Thread.start()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "start()"))]
    pub fn start(&self) {
        match self.absent {}
    }
}

/// `Foundation.TimeZone`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.TimeZone"))]
pub struct TimeZone {
    pub(crate) absent: Absent,
}

impl Clone for TimeZone {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
