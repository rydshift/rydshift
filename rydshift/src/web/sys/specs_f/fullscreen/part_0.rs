// What `fullscreen` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.fullscreenEnabled`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenEnabled`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fullscreenEnabled"))]
    pub fn fullscreen_enabled(
        &self,
        feature: crate::web::sys::features::DocumentFullscreenEnabled,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.fullscreen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreen`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fullscreen"))]
    pub fn fullscreen(&self, feature: crate::web::sys::features::DocumentFullscreen) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.exitFullscreen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.exitFullscreen`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "exitFullscreen", throws, promise)
    )]
    pub fn exit_fullscreen(
        &self,
        feature: crate::web::sys::features::DocumentExitFullscreen,
    ) -> Option<Promised<Result<(), JsError>>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onfullscreenchange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onfullscreenchange"))]
    pub fn onfullscreenchange(
        &self,
        feature: crate::web::sys::features::DocumentOnfullscreenchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onfullscreenchange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onfullscreenchange"))]
    pub fn set_onfullscreenchange(
        &self,
        feature: crate::web::sys::features::DocumentOnfullscreenchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onfullscreenerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onfullscreenerror"))]
    pub fn onfullscreenerror(
        &self,
        feature: crate::web::sys::features::DocumentOnfullscreenerror,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onfullscreenerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onfullscreenerror"))]
    pub fn set_onfullscreenerror(
        &self,
        feature: crate::web::sys::features::DocumentOnfullscreenerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.fullscreenElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fullscreenElement"))]
    pub fn fullscreen_element(
        &self,
        feature: crate::web::sys::features::DocumentFullscreenElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }
}

impl ShadowRoot {
    /// `ShadowRoot.fullscreenElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.fullscreenElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fullscreenElement"))]
    pub fn fullscreen_element(
        &self,
        feature: crate::web::sys::features::ShadowRootFullscreenElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }
}
