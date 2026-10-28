// What `intersection-observer` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IntersectionObserver`: [MDN](https://developer.mozilla.org/docs/Web/API/IntersectionObserver).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IntersectionObserver"))]
pub struct IntersectionObserver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IntersectionObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IntersectionObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IntersectionObserver {}

impl Handle for IntersectionObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IntersectionObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IntersectionObserver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IntersectionObserver {
    /// `new IntersectionObserver(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "IntersectionObserver", throws)
    )]
    pub fn new(scope: &Window, callback: &JsFunction) -> Result<IntersectionObserver, JsError> {
        let _ = callback;
        match scope.absent {}
    }

    /// `new IntersectionObserver(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "IntersectionObserver", throws)
    )]
    pub fn new_with_options(
        scope: &Window,
        callback: &JsFunction,
        options: &IntersectionObserverInit,
    ) -> Result<IntersectionObserver, JsError> {
        let _ = (callback, options);
        match scope.absent {}
    }

    /// `IntersectionObserver.root`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "root"))]
    pub fn root(&self) -> Option<ElementOrDocument> {
        match self.absent {}
    }

    /// `IntersectionObserver.rootMargin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rootMargin"))]
    pub fn root_margin(&self) -> String {
        match self.absent {}
    }

    /// `IntersectionObserver.scrollMargin`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IntersectionObserver.scrollMargin`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollMargin"))]
    pub fn scroll_margin(
        &self,
        feature: crate::web::sys::features::IntersectionObserverScrollMargin,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `IntersectionObserver.thresholds`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "thresholds"))]
    pub fn thresholds(&self) -> Vec<f64> {
        match self.absent {}
    }

    /// `IntersectionObserver.delay`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserver.delay`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "delay"))]
    pub fn delay(&self, feature: crate::web::sys::features::IntersectionObserverDelay) -> i32 {
        let _ = feature;
        match self.absent {}
    }

    /// `IntersectionObserver.trackVisibility`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserver.trackVisibility`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "trackVisibility"))]
    pub fn track_visibility(
        &self,
        feature: crate::web::sys::features::IntersectionObserverTrackVisibility,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `IntersectionObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe"))]
    pub fn observe(&self, target: &Element) {
        let _ = target;
        match self.absent {}
    }

    /// `IntersectionObserver.unobserve`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unobserve"))]
    pub fn unobserve(&self, target: &Element) {
        let _ = target;
        match self.absent {}
    }
}

impl IntersectionObserver {
    /// `IntersectionObserver.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect"))]
    pub fn disconnect(&self) {
        match self.absent {}
    }

    /// `IntersectionObserver.takeRecords`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "takeRecords"))]
    pub fn take_records(&self) -> Vec<IntersectionObserverEntry> {
        match self.absent {}
    }
}

/// `IntersectionObserverEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/IntersectionObserverEntry).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IntersectionObserverEntry"))]
pub struct IntersectionObserverEntry {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IntersectionObserverEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IntersectionObserverEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IntersectionObserverEntry {}

impl Handle for IntersectionObserverEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IntersectionObserverEntry {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "IntersectionObserverEntry")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
