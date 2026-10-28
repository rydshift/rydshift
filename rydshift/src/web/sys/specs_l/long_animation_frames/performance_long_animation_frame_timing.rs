// What `long-animation-frames` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PerformanceLongAnimationFrameTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceLongAnimationFrameTiming).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "PerformanceLongAnimationFrameTiming")
)]
pub struct PerformanceLongAnimationFrameTiming {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceLongAnimationFrameTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceLongAnimationFrameTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceLongAnimationFrameTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceLongAnimationFrameTiming {}

impl Handle for PerformanceLongAnimationFrameTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceLongAnimationFrameTiming {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "PerformanceLongAnimationFrameTiming")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceLongAnimationFrameTiming {
    /// `PerformanceLongAnimationFrameTiming.startTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startTime"))]
    pub fn start_time(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.duration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.entryType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "entryType"))]
    pub fn entry_type(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.renderStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.renderStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "renderStart"))]
    pub fn render_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.styleAndLayoutStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.styleAndLayoutStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "styleAndLayoutStart"))]
    pub fn style_and_layout_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.blockingDuration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.blockingDuration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "blockingDuration"))]
    pub fn blocking_duration(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.firstUIEventTimestamp`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.firstUIEventTimestamp`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "firstUIEventTimestamp"))]
    pub fn first_ui_event_timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.scripts`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.scripts`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scripts"))]
    pub fn scripts(&self) -> Vec<PerformanceScriptTiming> {
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `PerformanceScriptTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceScriptTiming).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceScriptTiming"))]
pub struct PerformanceScriptTiming {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceScriptTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceScriptTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceScriptTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceScriptTiming {}

impl Handle for PerformanceScriptTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceScriptTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceScriptTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
