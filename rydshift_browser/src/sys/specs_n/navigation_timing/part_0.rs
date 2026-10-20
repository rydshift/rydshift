// What `navigation-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Performance {
    /// `Performance.timing`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Performance.timing`).
    #[cfg_attr(rydshift, rydshift::host(getter = "timing"))]
    pub fn timing(&self) -> PerformanceTiming {
        match self.absent {}
    }

    /// `Performance.navigation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Performance.navigation`).
    #[cfg_attr(rydshift, rydshift::host(getter = "navigation"))]
    pub fn navigation(
        &self,
        feature: crate::features::PerformanceNavigation,
    ) -> PerformanceNavigation {
        let _ = feature;
        match self.absent {}
    }
}

/// `PerformanceNavigationTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceNavigationTiming).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "PerformanceNavigationTiming"))]
pub struct PerformanceNavigationTiming {
    pub(in crate::sys) parent: PerformanceResourceTiming,
}

impl std::ops::Deref for PerformanceNavigationTiming {
    type Target = PerformanceResourceTiming;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &PerformanceResourceTiming {
        &self.parent
    }
}

impl Clone for PerformanceNavigationTiming {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceNavigationTiming {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceNavigationTiming {}

impl Handle for PerformanceNavigationTiming {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceNavigationTiming {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PerformanceNavigationTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceNavigationTiming {
    /// `PerformanceNavigationTiming.unloadEventStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "unloadEventStart"))]
    pub fn unload_event_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.unloadEventEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "unloadEventEnd"))]
    pub fn unload_event_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.domInteractive`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "domInteractive"))]
    pub fn dom_interactive(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.domContentLoadedEventStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "domContentLoadedEventStart"))]
    pub fn dom_content_loaded_event_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.domContentLoadedEventEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "domContentLoadedEventEnd"))]
    pub fn dom_content_loaded_event_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.domComplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "domComplete"))]
    pub fn dom_complete(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.loadEventStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "loadEventStart"))]
    pub fn load_event_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.loadEventEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "loadEventEnd"))]
    pub fn load_event_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> NavigationTimingType {
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.redirectCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "redirectCount"))]
    pub fn redirect_count(&self) -> u16 {
        match self.absent {}
    }
}

impl PerformanceNavigationTiming {
    /// `PerformanceNavigationTiming.criticalCHRestart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.criticalCHRestart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "criticalCHRestart"))]
    pub fn critical_ch_restart(
        &self,
        feature: crate::features::PerformanceNavigationTimingCriticalChRestart,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.notRestoredReasons`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.notRestoredReasons`).
    #[cfg_attr(rydshift, rydshift::host(getter = "notRestoredReasons"))]
    pub fn not_restored_reasons(
        &self,
        feature: crate::features::PerformanceNavigationTimingNotRestoredReasons,
    ) -> Option<NotRestoredReasons> {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.confidence`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.confidence`).
    #[cfg_attr(rydshift, rydshift::host(getter = "confidence"))]
    pub fn confidence(
        &self,
        feature: crate::features::PerformanceNavigationTimingConfidence,
    ) -> PerformanceTimingConfidence {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceNavigationTiming.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}
