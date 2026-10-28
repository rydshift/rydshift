// What `longtasks` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PerformanceLongTaskTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceLongTaskTiming).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongTaskTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceLongTaskTiming"))]
pub struct PerformanceLongTaskTiming {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceLongTaskTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceLongTaskTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceLongTaskTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceLongTaskTiming {}

impl Handle for PerformanceLongTaskTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceLongTaskTiming {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "PerformanceLongTaskTiming")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceLongTaskTiming {
    /// `PerformanceLongTaskTiming.startTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startTime"))]
    pub fn start_time(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceLongTaskTiming.duration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceLongTaskTiming.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceLongTaskTiming.entryType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "entryType"))]
    pub fn entry_type(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceLongTaskTiming.attribution`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongTaskTiming.attribution`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "attribution"))]
    pub fn attribution(&self) -> Vec<TaskAttributionTiming> {
        match self.absent {}
    }

    /// `PerformanceLongTaskTiming.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongTaskTiming.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `TaskAttributionTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/TaskAttributionTiming).
/// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TaskAttributionTiming"))]
pub struct TaskAttributionTiming {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for TaskAttributionTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for TaskAttributionTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TaskAttributionTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TaskAttributionTiming {}

impl Handle for TaskAttributionTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TaskAttributionTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TaskAttributionTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
