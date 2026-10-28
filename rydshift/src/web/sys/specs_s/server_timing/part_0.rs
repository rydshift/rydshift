// What `server-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PerformanceResourceTiming {
    /// `PerformanceResourceTiming.serverTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serverTiming"))]
    pub fn server_timing(&self) -> Vec<PerformanceServerTiming> {
        match self.absent {}
    }
}

/// `PerformanceServerTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceServerTiming).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceServerTiming"))]
pub struct PerformanceServerTiming {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PerformanceServerTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceServerTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceServerTiming {}

impl Handle for PerformanceServerTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceServerTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceServerTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceServerTiming {
    /// `PerformanceServerTiming.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceServerTiming.duration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceServerTiming.description`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceServerTiming.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}
