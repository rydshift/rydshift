// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.anchors`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.anchors`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "anchors"))]
    pub fn anchors(&self, feature: crate::web::sys::features::DocumentAnchors) -> HtmlCollection {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.applets`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.applets`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "applets"))]
    pub fn applets(&self, feature: crate::web::sys::features::DocumentApplets) -> HtmlCollection {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.clear`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.clear`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self, feature: crate::web::sys::features::DocumentClear) {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.captureEvents`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.captureEvents`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "captureEvents"))]
    pub fn capture_events(&self, feature: crate::web::sys::features::DocumentCaptureEvents) {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.releaseEvents`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.releaseEvents`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "releaseEvents"))]
    pub fn release_events(&self, feature: crate::web::sys::features::DocumentReleaseEvents) {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.all`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.all`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "all"))]
    pub fn all(&self, feature: crate::web::sys::features::DocumentAll) -> HtmlAllCollection {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.activeElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activeElement"))]
    pub fn active_element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Document.onauxclick`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onauxclick"))]
    pub fn onauxclick(&self, feature: crate::web::sys::features::DocumentOnauxclick) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onauxclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onauxclick"))]
    pub fn set_onauxclick(
        &self,
        feature: crate::web::sys::features::DocumentOnauxclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onbeforeinput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeinput"))]
    pub fn onbeforeinput(&self) -> JsValue {
        match self.absent {}
    }
}
