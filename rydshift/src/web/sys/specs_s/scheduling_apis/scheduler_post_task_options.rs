// What `scheduling-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `SchedulerPostTaskOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SchedulerPostTaskOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "priority"))]
    pub priority: Option<TaskPriority>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "delay"))]
    pub delay: Option<u64>,
}

/// The dictionary `TaskPriorityChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct TaskPriorityChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "previousPriority"))]
    pub previous_priority: TaskPriority,
}

/// The enumeration `TaskPriority`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TaskPriority {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "user-blocking"))]
    UserBlocking,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "user-visible"))]
    UserVisible,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "background"))]
    Background,
}

/// The dictionary `TaskControllerInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TaskControllerInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "priority"))]
    pub priority: Option<TaskPriority>,
}

/// The dictionary `TaskSignalAnyInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TaskSignalAnyInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "priority"))]
    pub priority: Option<TaskPriorityOrTaskSignal>,
}
