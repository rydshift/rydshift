// What `navigation-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PerformanceTiming {
    /// `PerformanceTiming.secureConnectionStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.secureConnectionStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "secureConnectionStart"))]
    pub fn secure_connection_start(
        &self,
        feature: crate::web::sys::features::PerformanceTimingSecureConnectionStart,
    ) -> u64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceTiming.requestStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.requestStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "requestStart"))]
    pub fn request_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.responseStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.responseStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "responseStart"))]
    pub fn response_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.responseEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.responseEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "responseEnd"))]
    pub fn response_end(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.domLoading`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.domLoading`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "domLoading"))]
    pub fn dom_loading(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.domInteractive`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.domInteractive`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "domInteractive"))]
    pub fn dom_interactive(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.domContentLoadedEventStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.domContentLoadedEventStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "domContentLoadedEventStart"))]
    pub fn dom_content_loaded_event_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.domContentLoadedEventEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.domContentLoadedEventEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "domContentLoadedEventEnd"))]
    pub fn dom_content_loaded_event_end(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.domComplete`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.domComplete`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "domComplete"))]
    pub fn dom_complete(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.loadEventStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.loadEventStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loadEventStart"))]
    pub fn load_event_start(&self) -> u64 {
        match self.absent {}
    }
}

impl PerformanceTiming {
    /// `PerformanceTiming.loadEventEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.loadEventEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loadEventEnd"))]
    pub fn load_event_end(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self, feature: crate::web::sys::features::PerformanceTimingToJson) -> JsValue {
        let _ = feature;
        match self.absent {}
    }
}

/// `PerformanceNavigation`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceNavigation).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceNavigation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceNavigation"))]
pub struct PerformanceNavigation {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PerformanceNavigation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceNavigation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceNavigation {}

impl Handle for PerformanceNavigation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceNavigation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceNavigation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
