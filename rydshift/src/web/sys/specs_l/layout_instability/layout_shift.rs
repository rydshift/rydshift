// What `layout-instability` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `LayoutShift`: [MDN](https://developer.mozilla.org/docs/Web/API/LayoutShift).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "LayoutShift"))]
pub struct LayoutShift {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for LayoutShift {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for LayoutShift {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LayoutShift {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LayoutShift {}

impl Handle for LayoutShift {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LayoutShift {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "LayoutShift"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LayoutShift {
    /// `LayoutShift.value`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// `LayoutShift.hadRecentInput`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.hadRecentInput`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hadRecentInput"))]
    pub fn had_recent_input(&self) -> bool {
        match self.absent {}
    }

    /// `LayoutShift.lastInputTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.lastInputTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastInputTime"))]
    pub fn last_input_time(&self) -> f64 {
        match self.absent {}
    }

    /// `LayoutShift.sources`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.sources`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sources"))]
    pub fn sources(
        &self,
        feature: crate::web::sys::features::LayoutShiftSources,
    ) -> Vec<LayoutShiftAttribution> {
        let _ = feature;
        match self.absent {}
    }

    /// `LayoutShift.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `LayoutShiftAttribution`: [MDN](https://developer.mozilla.org/docs/Web/API/LayoutShiftAttribution).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "LayoutShiftAttribution"))]
pub struct LayoutShiftAttribution {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for LayoutShiftAttribution {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LayoutShiftAttribution {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LayoutShiftAttribution {}

impl Handle for LayoutShiftAttribution {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LayoutShiftAttribution {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "LayoutShiftAttribution"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LayoutShiftAttribution {
    /// `LayoutShiftAttribution.node`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution.node`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "node"))]
    pub fn node(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `LayoutShiftAttribution.previousRect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution.previousRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "previousRect"))]
    pub fn previous_rect(&self) -> DomRectReadOnly {
        match self.absent {}
    }

    /// `LayoutShiftAttribution.currentRect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution.currentRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentRect"))]
    pub fn current_rect(&self) -> DomRectReadOnly {
        match self.absent {}
    }
}
