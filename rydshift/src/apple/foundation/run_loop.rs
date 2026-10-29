// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.RunLoop`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.RunLoop"))]
pub struct RunLoop {
    pub(crate) absent: Absent,
}

impl Clone for RunLoop {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RunLoop {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.RunLoop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<RunLoop> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &RunLoop) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl RunLoop {
    /// `Foundation.RunLoop.now`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "now"))]
    pub fn now(&self) -> RunLoopSchedulerTimeType {
        match self.absent {}
    }

    /// `Foundation.RunLoop.minimumTolerance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumTolerance"))]
    pub fn minimum_tolerance(&self) -> RunLoopSchedulerTimeTypeStride {
        match self.absent {}
    }

    /// `Foundation.RunLoop.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> RunLoop {
        platform.never()
    }

    /// `Foundation.RunLoop.main`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "main"))]
    pub fn main(platform: Platform) -> RunLoop {
        platform.never()
    }

    /// `Foundation.RunLoop.currentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentMode"))]
    pub fn current_mode(&self) -> Option<RunLoopMode> {
        match self.absent {}
    }

    /// `Foundation.RunLoop.add(_:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(_:forMode:)"))]
    pub fn add_for_mode_timer(&self, timer: &Timer, mode: &RunLoopMode) {
        let _ = (timer, mode);
        match self.absent {}
    }

    /// `Foundation.RunLoop.add(_:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(_:forMode:)"))]
    pub fn add_for_mode_port(&self, a_port: &Port, mode: &RunLoopMode) {
        let _ = (a_port, mode);
        match self.absent {}
    }

    /// `Foundation.RunLoop.remove(_:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:forMode:)"))]
    pub fn remove(&self, a_port: &Port, mode: &RunLoopMode) {
        let _ = (a_port, mode);
        match self.absent {}
    }

    /// `Foundation.RunLoop.limitDate(forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "limitDate(forMode:)"))]
    pub fn limit_date(&self, mode: &RunLoopMode) -> Option<Date> {
        let _ = mode;
        match self.absent {}
    }

    /// `Foundation.RunLoop.acceptInput(forMode:before:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "acceptInput(forMode:before:)")
    )]
    pub fn accept_input(&self, mode: &RunLoopMode, limit_date: &Date) {
        let _ = (mode, limit_date);
        match self.absent {}
    }
}

impl RunLoop {
    /// `Foundation.RunLoop.run()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "run()"))]
    pub fn run(&self) {
        match self.absent {}
    }

    /// `Foundation.RunLoop.run(until:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "run(until:)"))]
    pub fn run_until(&self, limit_date: &Date) {
        let _ = limit_date;
        match self.absent {}
    }

    /// `Foundation.RunLoop.run(mode:before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "run(mode:before:)"))]
    pub fn run_mode_before(&self, mode: &RunLoopMode, limit_date: &Date) -> bool {
        let _ = (mode, limit_date);
        match self.absent {}
    }

    /// `Foundation.RunLoop.perform(inModes:block:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "perform(inModes:block:)", callback = "hopped")
    )]
    pub fn perform_in_modes_block(&self, modes: &[&RunLoopMode], block: Box<dyn FnMut()>) {
        let _ = (modes, block);
        match self.absent {}
    }

    /// `Foundation.RunLoop.perform(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "perform(_:)", callback = "hopped")
    )]
    pub fn perform(&self, block: Box<dyn FnMut()>) {
        let _ = block;
        match self.absent {}
    }

    /// `Foundation.RunLoop.cancelPerformSelectors(withTarget:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancelPerformSelectors(withTarget:)")
    )]
    pub fn cancel_perform_selectors(&self, target: &NsObject) {
        let _ = target;
        match self.absent {}
    }

    /// `Foundation.RunLoop.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> RunLoop {
        platform.never()
    }
}

/// `Foundation.RunLoop.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.RunLoop.Mode"))]
pub struct RunLoopMode {
    pub(crate) absent: Absent,
}

impl Clone for RunLoopMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RunLoopMode {
    /// `Foundation.RunLoop.Mode.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> RunLoopMode {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.RunLoop.Mode.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> RunLoopMode {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.RunLoop.Mode.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> RunLoopMode {
        platform.never()
    }

    /// `Foundation.RunLoop.Mode.common`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "common"))]
    pub fn common(platform: Platform) -> RunLoopMode {
        platform.never()
    }
}

/// `Foundation.RunLoop.SchedulerOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.RunLoop.SchedulerOptions")
)]
pub struct RunLoopSchedulerOptions {
    pub(crate) absent: Absent,
}

impl Clone for RunLoopSchedulerOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
