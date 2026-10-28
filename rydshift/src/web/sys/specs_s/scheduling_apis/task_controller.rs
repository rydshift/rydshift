// What `scheduling-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TaskController`: [MDN](https://developer.mozilla.org/docs/Web/API/TaskController).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskController`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TaskController"))]
pub struct TaskController {
    pub(in crate::web::sys) parent: AbortController,
}

impl std::ops::Deref for TaskController {
    type Target = AbortController;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AbortController {
        &self.parent
    }
}

impl Clone for TaskController {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TaskController {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TaskController {}

impl Handle for TaskController {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TaskController {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TaskController"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TaskController {
    /// `new TaskController(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskController.TaskController`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TaskController"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::TaskController,
    ) -> TaskController {
        let _ = feature;
        match scope.absent {}
    }

    /// `new TaskController(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskController.TaskController`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TaskController"))]
    pub fn new_with_init(
        scope: &Global,
        feature: crate::web::sys::features::TaskController,
        init: &TaskControllerInit,
    ) -> TaskController {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `TaskController.setPriority`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskController.setPriority`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPriority", throws))]
    pub fn set_priority(&self, priority: TaskPriority) -> Result<(), JsError> {
        let _ = priority;
        match self.absent {}
    }
}

/// `TaskSignal`: [MDN](https://developer.mozilla.org/docs/Web/API/TaskSignal).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TaskSignal"))]
pub struct TaskSignal {
    pub(in crate::web::sys) parent: AbortSignal,
}

impl std::ops::Deref for TaskSignal {
    type Target = AbortSignal;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AbortSignal {
        &self.parent
    }
}

impl Clone for TaskSignal {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TaskSignal {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TaskSignal {}

impl Handle for TaskSignal {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TaskSignal {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TaskSignal"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TaskSignal {
    /// `TaskSignal.any`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.any_static`).
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "TaskSignal.any"))]
    pub fn any(
        scope: &Global,
        feature: crate::web::sys::features::TaskSignalAny,
        signals: &[AbortSignal],
    ) -> TaskSignal {
        let _ = (feature, signals);
        match scope.absent {}
    }

    /// `TaskSignal.any`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.any_static`).
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "TaskSignal.any"))]
    pub fn any_with_init(
        scope: &Global,
        feature: crate::web::sys::features::TaskSignalAny,
        signals: &[AbortSignal],
        init: &TaskSignalAnyInit,
    ) -> TaskSignal {
        let _ = (feature, signals, init);
        match scope.absent {}
    }

    /// `TaskSignal.priority`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.priority`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "priority"))]
    pub fn priority(&self) -> TaskPriority {
        match self.absent {}
    }

    /// `TaskSignal.onprioritychange`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.prioritychange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onprioritychange"))]
    pub fn onprioritychange(&self) -> JsValue {
        match self.absent {}
    }

    /// `TaskSignal.onprioritychange`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.prioritychange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onprioritychange"))]
    pub fn set_onprioritychange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Global {
    /// `Global.scheduler`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scheduler"))]
    pub fn scheduler(&self, feature: crate::web::sys::features::GlobalScheduler) -> Scheduler {
        let _ = feature;
        match self.absent {}
    }
}
