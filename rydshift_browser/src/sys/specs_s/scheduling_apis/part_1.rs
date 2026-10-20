// What `scheduling-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TaskController {
    /// `new TaskController(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskController.TaskController`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "TaskController"))]
    pub fn new(scope: &Global, feature: crate::features::TaskController) -> TaskController {
        let _ = feature;
        match scope.absent {}
    }

    /// `new TaskController(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskController.TaskController`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "TaskController"))]
    pub fn new_with_init(
        scope: &Global,
        feature: crate::features::TaskController,
        init: &TaskControllerInit,
    ) -> TaskController {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `TaskController.setPriority`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskController.setPriority`).
    #[cfg_attr(rydshift, rydshift::host(method = "setPriority", throws))]
    pub fn set_priority(&self, priority: TaskPriority) -> Result<(), JsError> {
        let _ = priority;
        match self.absent {}
    }
}

/// `TaskSignal`: [MDN](https://developer.mozilla.org/docs/Web/API/TaskSignal).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal`).
#[cfg_attr(rydshift, rydshift::host(interface = "TaskSignal"))]
pub struct TaskSignal {
    pub(in crate::sys) parent: AbortSignal,
}

impl std::ops::Deref for TaskSignal {
    type Target = AbortSignal;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AbortSignal {
        &self.parent
    }
}

impl Clone for TaskSignal {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TaskSignal {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TaskSignal {}

impl Handle for TaskSignal {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TaskSignal {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TaskSignal"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TaskSignal {
    /// `TaskSignal.any`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.any_static`).
    #[cfg_attr(rydshift, rydshift::host(static_method = "TaskSignal.any"))]
    pub fn any(
        scope: &Global,
        feature: crate::features::TaskSignalAny,
        signals: &[AbortSignal],
    ) -> TaskSignal {
        let _ = (feature, signals);
        match scope.absent {}
    }

    /// `TaskSignal.any`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.any_static`).
    #[cfg_attr(rydshift, rydshift::host(static_method = "TaskSignal.any"))]
    pub fn any_with_init(
        scope: &Global,
        feature: crate::features::TaskSignalAny,
        signals: &[AbortSignal],
        init: &TaskSignalAnyInit,
    ) -> TaskSignal {
        let _ = (feature, signals, init);
        match scope.absent {}
    }

    /// `TaskSignal.priority`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.priority`).
    #[cfg_attr(rydshift, rydshift::host(getter = "priority"))]
    pub fn priority(&self) -> TaskPriority {
        match self.absent {}
    }

    /// `TaskSignal.onprioritychange`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.prioritychange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onprioritychange"))]
    pub fn onprioritychange(&self) -> JsValue {
        match self.absent {}
    }

    /// `TaskSignal.onprioritychange`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.prioritychange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onprioritychange"))]
    pub fn set_onprioritychange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Window {
    /// `Window.scheduler`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
    #[cfg_attr(rydshift, rydshift::host(getter = "scheduler"))]
    pub fn scheduler(&self, feature: crate::features::WindowScheduler) -> Scheduler {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.scheduler`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
    #[cfg_attr(rydshift, rydshift::host(getter = "scheduler"))]
    pub fn scheduler(&self, feature: crate::features::WorkerGlobalScopeScheduler) -> Scheduler {
        let _ = feature;
        match self.absent {}
    }
}

impl Global {
    /// `Global.scheduler`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
    #[cfg_attr(rydshift, rydshift::host(getter = "scheduler"))]
    pub fn scheduler(&self, feature: crate::features::GlobalScheduler) -> Scheduler {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `SchedulerPostTaskOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SchedulerPostTaskOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift::host(member = "priority"))]
    pub priority: Option<TaskPriority>,
    #[cfg_attr(rydshift, rydshift::host(member = "delay"))]
    pub delay: Option<u64>,
}

/// The dictionary `TaskPriorityChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct TaskPriorityChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "previousPriority"))]
    pub previous_priority: TaskPriority,
}
