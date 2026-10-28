// What `scheduling-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.scheduler`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scheduler"))]
    pub fn scheduler(&self, feature: crate::web::sys::features::WindowScheduler) -> Scheduler {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.scheduler`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scheduler"))]
    pub fn scheduler(
        &self,
        feature: crate::web::sys::features::WorkerGlobalScopeScheduler,
    ) -> Scheduler {
        let _ = feature;
        match self.absent {}
    }
}

/// `Scheduler`: [MDN](https://developer.mozilla.org/docs/Web/API/Scheduler).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Scheduler`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Scheduler"))]
pub struct Scheduler {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Scheduler {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Scheduler {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Scheduler {}

impl Handle for Scheduler {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Scheduler {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Scheduler"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Scheduler {
    /// `Scheduler.postTask`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Scheduler.postTask`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postTask", throws, promise))]
    pub fn post_task(&self, callback: &JsFunction) -> Promised<Result<JsValue, JsError>> {
        let _ = callback;
        match self.absent {}
    }

    /// `Scheduler.postTask`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Scheduler.postTask`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postTask", throws, promise))]
    pub fn post_task_with_options(
        &self,
        callback: &JsFunction,
        options: &SchedulerPostTaskOptions,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = (callback, options);
        match self.absent {}
    }

    /// `Scheduler.yield`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Scheduler.yield`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "yield", throws, promise))]
    pub fn yield_(
        &self,
        feature: crate::web::sys::features::SchedulerYield,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// `TaskPriorityChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TaskPriorityChangeEvent).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskPriorityChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TaskPriorityChangeEvent"))]
pub struct TaskPriorityChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for TaskPriorityChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for TaskPriorityChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TaskPriorityChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TaskPriorityChangeEvent {}

impl Handle for TaskPriorityChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TaskPriorityChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TaskPriorityChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TaskPriorityChangeEvent {
    /// `new TaskPriorityChangeEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskPriorityChangeEvent.TaskPriorityChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "TaskPriorityChangeEvent", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::TaskPriorityChangeEvent,
        type_: &str,
        priority_change_event_init_dict: &TaskPriorityChangeEventInit,
    ) -> Result<TaskPriorityChangeEvent, JsError> {
        let _ = (feature, type_, priority_change_event_init_dict);
        match scope.absent {}
    }

    /// `TaskPriorityChangeEvent.previousPriority`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskPriorityChangeEvent.previousPriority`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "previousPriority"))]
    pub fn previous_priority(&self) -> TaskPriority {
        match self.absent {}
    }
}
