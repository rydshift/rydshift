// What `navigation-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PerformanceTimingConfidence`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceTimingConfidence).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceTimingConfidence`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "PerformanceTimingConfidence")
)]
pub struct PerformanceTimingConfidence {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PerformanceTimingConfidence {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceTimingConfidence {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceTimingConfidence {}

impl Handle for PerformanceTimingConfidence {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceTimingConfidence {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "PerformanceTimingConfidence")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceTimingConfidence {
    /// `PerformanceTimingConfidence.randomizedTriggerRate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceTimingConfidence.randomizedTriggerRate`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "randomizedTriggerRate"))]
    pub fn randomized_trigger_rate(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceTimingConfidence.value`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceTimingConfidence.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> PerformanceTimingConfidenceValue {
        match self.absent {}
    }

    /// `PerformanceTimingConfidence.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceTimingConfidence.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `PerformanceTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceTiming).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceTiming"))]
pub struct PerformanceTiming {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PerformanceTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceTiming {}

impl Handle for PerformanceTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
