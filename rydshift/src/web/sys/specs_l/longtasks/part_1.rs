// What `longtasks` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TaskAttributionTiming {
    /// `TaskAttributionTiming.startTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startTime"))]
    pub fn start_time(&self) -> f64 {
        match self.absent {}
    }

    /// `TaskAttributionTiming.duration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `TaskAttributionTiming.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `TaskAttributionTiming.entryType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "entryType"))]
    pub fn entry_type(&self) -> String {
        match self.absent {}
    }

    /// `TaskAttributionTiming.containerType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming.containerType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "containerType"))]
    pub fn container_type(&self) -> String {
        match self.absent {}
    }

    /// `TaskAttributionTiming.containerSrc`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming.containerSrc`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "containerSrc"))]
    pub fn container_src(&self) -> String {
        match self.absent {}
    }

    /// `TaskAttributionTiming.containerId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming.containerId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "containerId"))]
    pub fn container_id(&self) -> String {
        match self.absent {}
    }

    /// `TaskAttributionTiming.containerName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming.containerName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "containerName"))]
    pub fn container_name(&self) -> String {
        match self.absent {}
    }

    /// `TaskAttributionTiming.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}
