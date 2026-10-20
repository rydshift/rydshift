// What `scheduling-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `TaskPriority`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TaskPriority {
    #[cfg_attr(rydshift, rydshift::host(value = "user-blocking"))]
    UserBlocking,
    #[cfg_attr(rydshift, rydshift::host(value = "user-visible"))]
    UserVisible,
    #[cfg_attr(rydshift, rydshift::host(value = "background"))]
    Background,
}

/// The dictionary `TaskControllerInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct TaskControllerInit {
    #[cfg_attr(rydshift, rydshift::host(member = "priority"))]
    pub priority: Option<TaskPriority>,
}

/// The dictionary `TaskSignalAnyInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct TaskSignalAnyInit {
    #[cfg_attr(rydshift, rydshift::host(member = "priority"))]
    pub priority: Option<TaskPriorityOrTaskSignal>,
}
