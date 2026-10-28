// What `prerendering-revamped` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.prerendering`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.prerendering`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "prerendering"))]
    pub fn prerendering(&self, feature: crate::web::sys::features::DocumentPrerendering) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onprerenderingchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.prerenderingchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onprerenderingchange"))]
    pub fn onprerenderingchange(
        &self,
        feature: crate::web::sys::features::DocumentOnprerenderingchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onprerenderingchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.prerenderingchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onprerenderingchange"))]
    pub fn set_onprerenderingchange(
        &self,
        feature: crate::web::sys::features::DocumentOnprerenderingchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl PerformanceNavigationTiming {
    /// `PerformanceNavigationTiming.activationStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.activationStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activationStart"))]
    pub fn activation_start(
        &self,
        feature: crate::web::sys::features::PerformanceNavigationTimingActivationStart,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}
