// What `event-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PerformanceEventTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceEventTiming).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceEventTiming"))]
pub struct PerformanceEventTiming {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceEventTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceEventTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceEventTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceEventTiming {}

impl Handle for PerformanceEventTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceEventTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceEventTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceEventTiming {
    /// `PerformanceEventTiming.processingStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.processingStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "processingStart"))]
    pub fn processing_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceEventTiming.processingEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.processingEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "processingEnd"))]
    pub fn processing_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceEventTiming.cancelable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.cancelable`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cancelable"))]
    pub fn cancelable(&self) -> bool {
        match self.absent {}
    }

    /// `PerformanceEventTiming.target`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.target`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(
        &self,
        feature: crate::web::sys::features::PerformanceEventTimingTarget,
    ) -> Option<Node> {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceEventTiming.interactionId`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.interactionId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interactionId"))]
    pub fn interaction_id(
        &self,
        feature: crate::web::sys::features::PerformanceEventTimingInteractionId,
    ) -> u64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceEventTiming.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `EventCounts`: [MDN](https://developer.mozilla.org/docs/Web/API/EventCounts).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EventCounts"))]
pub struct EventCounts {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for EventCounts {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EventCounts {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EventCounts {}

impl Handle for EventCounts {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EventCounts {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "EventCounts"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
