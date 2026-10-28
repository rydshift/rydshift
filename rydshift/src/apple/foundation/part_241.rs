// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Timer {
    /// `Foundation.Timer.fire()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fire()"))]
    pub fn fire(&self) {
        match self.absent {}
    }

    /// `Foundation.Timer.fireDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fireDate"))]
    pub fn fire_date(&self) -> Date {
        match self.absent {}
    }

    /// Sets `Foundation.Timer.fireDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fireDate", set))]
    pub fn set_fire_date(&self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Timer.timeInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeInterval"))]
    pub fn time_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.Timer.tolerance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tolerance"))]
    pub fn tolerance(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.Timer.tolerance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tolerance", set))]
    pub fn set_tolerance(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Timer.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `Foundation.Timer.isValid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isValid"))]
    pub fn is_valid(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Timer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Timer {
        platform.never()
    }
}

/// `Foundation.Timer.TimerPublisher`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.Timer.TimerPublisher")
)]
pub struct TimerTimerPublisher {
    absent: Absent,
}

impl Clone for TimerTimerPublisher {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TimerTimerPublisher {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &TimerTimerPublisher) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl TimerTimerPublisher {
    /// `Foundation.Timer.TimerPublisher.interval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interval"))]
    pub fn interval(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.Timer.TimerPublisher.tolerance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tolerance"))]
    pub fn tolerance(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `Foundation.Timer.TimerPublisher.runLoop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "runLoop"))]
    pub fn run_loop(&self) -> RunLoop {
        match self.absent {}
    }

    /// `Foundation.Timer.TimerPublisher.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> Option<RunLoopSchedulerOptions> {
        match self.absent {}
    }
}

/// `Foundation.UndoManager`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UndoManager", main_actor)
)]
pub struct UndoManager {
    absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UndoManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UndoManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.UndoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UndoManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UndoManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UndoManager {
    /// `Foundation.UndoManager.setActionName(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setActionName(_:)"))]
    pub fn set_action_name_option_localized_string_resource(
        &self,
        action_name_resource: Option<&LocalizedStringResource>,
    ) {
        let _ = action_name_resource;
        match self.absent {}
    }

    /// `Foundation.UndoManager.beginUndoGrouping()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginUndoGrouping()"))]
    pub fn begin_undo_grouping(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.endUndoGrouping()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endUndoGrouping()"))]
    pub fn end_undo_grouping(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.groupingLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingLevel"))]
    pub fn grouping_level(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.UndoManager.disableUndoRegistration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "disableUndoRegistration()"))]
    pub fn disable_undo_registration(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.enableUndoRegistration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enableUndoRegistration()"))]
    pub fn enable_undo_registration(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.isUndoRegistrationEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUndoRegistrationEnabled"))]
    pub fn is_undo_registration_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.UndoManager.groupsByEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupsByEvent"))]
    pub fn groups_by_event(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.UndoManager.groupsByEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupsByEvent", set))]
    pub fn set_groups_by_event(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.UndoManager.levelsOfUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "levelsOfUndo"))]
    pub fn levels_of_undo(&self) -> isize {
        match self.absent {}
    }
}
