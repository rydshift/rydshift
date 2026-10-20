// What `event-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Performance {
    /// `Performance.eventCounts`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Performance.eventCounts`).
    #[cfg_attr(rydshift, rydshift::host(getter = "eventCounts"))]
    pub fn event_counts(&self, feature: crate::features::PerformanceEventCounts) -> EventCounts {
        let _ = feature;
        match self.absent {}
    }

    /// `Performance.interactionCount`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Performance.interactionCount`).
    #[cfg_attr(rydshift, rydshift::host(getter = "interactionCount"))]
    pub fn interaction_count(&self, feature: crate::features::PerformanceInteractionCount) -> u64 {
        let _ = feature;
        match self.absent {}
    }
}

/// `PerformanceEventTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceEventTiming).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming`).
#[cfg_attr(rydshift, rydshift::host(interface = "PerformanceEventTiming"))]
pub struct PerformanceEventTiming {
    pub(in crate::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceEventTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceEventTiming {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceEventTiming {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceEventTiming {}

impl Handle for PerformanceEventTiming {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceEventTiming {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PerformanceEventTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceEventTiming {
    /// `PerformanceEventTiming.processingStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.processingStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "processingStart"))]
    pub fn processing_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceEventTiming.processingEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.processingEnd`).
    #[cfg_attr(rydshift, rydshift::host(getter = "processingEnd"))]
    pub fn processing_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceEventTiming.cancelable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.cancelable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "cancelable"))]
    pub fn cancelable(&self) -> bool {
        match self.absent {}
    }

    /// `PerformanceEventTiming.target`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.target`).
    #[cfg_attr(rydshift, rydshift::host(getter = "target"))]
    pub fn target(&self, feature: crate::features::PerformanceEventTimingTarget) -> Option<Node> {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceEventTiming.interactionId`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.interactionId`).
    #[cfg_attr(rydshift, rydshift::host(getter = "interactionId"))]
    pub fn interaction_id(
        &self,
        feature: crate::features::PerformanceEventTimingInteractionId,
    ) -> u64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceEventTiming.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `EventCounts`: [MDN](https://developer.mozilla.org/docs/Web/API/EventCounts).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts`).
#[cfg_attr(rydshift, rydshift::host(interface = "EventCounts"))]
pub struct EventCounts {
    pub(in crate::sys) absent: Absent,
}

impl Clone for EventCounts {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EventCounts {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EventCounts {}

impl Handle for EventCounts {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EventCounts {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "EventCounts"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
