// What `layout-instability` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `LayoutShift`: [MDN](https://developer.mozilla.org/docs/Web/API/LayoutShift).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift`).
#[cfg_attr(rydshift, rydshift::host(interface = "LayoutShift"))]
pub struct LayoutShift {
    pub(in crate::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for LayoutShift {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for LayoutShift {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LayoutShift {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LayoutShift {}

impl Handle for LayoutShift {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LayoutShift {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "LayoutShift"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LayoutShift {
    /// `LayoutShift.value`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.value`).
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// `LayoutShift.hadRecentInput`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.hadRecentInput`).
    #[cfg_attr(rydshift, rydshift::host(getter = "hadRecentInput"))]
    pub fn had_recent_input(&self) -> bool {
        match self.absent {}
    }

    /// `LayoutShift.lastInputTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.lastInputTime`).
    #[cfg_attr(rydshift, rydshift::host(getter = "lastInputTime"))]
    pub fn last_input_time(&self) -> f64 {
        match self.absent {}
    }

    /// `LayoutShift.sources`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.sources`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sources"))]
    pub fn sources(
        &self,
        feature: crate::features::LayoutShiftSources,
    ) -> Vec<LayoutShiftAttribution> {
        let _ = feature;
        match self.absent {}
    }

    /// `LayoutShift.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `LayoutShiftAttribution`: [MDN](https://developer.mozilla.org/docs/Web/API/LayoutShiftAttribution).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution`).
#[cfg_attr(rydshift, rydshift::host(interface = "LayoutShiftAttribution"))]
pub struct LayoutShiftAttribution {
    pub(in crate::sys) absent: Absent,
}

impl Clone for LayoutShiftAttribution {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LayoutShiftAttribution {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LayoutShiftAttribution {}

impl Handle for LayoutShiftAttribution {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LayoutShiftAttribution {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "LayoutShiftAttribution"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LayoutShiftAttribution {
    /// `LayoutShiftAttribution.node`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution.node`).
    #[cfg_attr(rydshift, rydshift::host(getter = "node"))]
    pub fn node(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `LayoutShiftAttribution.previousRect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution.previousRect`).
    #[cfg_attr(rydshift, rydshift::host(getter = "previousRect"))]
    pub fn previous_rect(&self) -> DomRectReadOnly {
        match self.absent {}
    }

    /// `LayoutShiftAttribution.currentRect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution.currentRect`).
    #[cfg_attr(rydshift, rydshift::host(getter = "currentRect"))]
    pub fn current_rect(&self) -> DomRectReadOnly {
        match self.absent {}
    }
}
