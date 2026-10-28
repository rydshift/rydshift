// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.ontouchstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontouchstart"))]
    pub fn ontouchstart(
        &self,
        feature: crate::web::sys::features::DocumentOntouchstart,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.ontouchstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontouchstart"))]
    pub fn set_ontouchstart(
        &self,
        feature: crate::web::sys::features::DocumentOntouchstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.ontouchend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontouchend"))]
    pub fn ontouchend(&self, feature: crate::web::sys::features::DocumentOntouchend) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.ontouchend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontouchend"))]
    pub fn set_ontouchend(
        &self,
        feature: crate::web::sys::features::DocumentOntouchend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.ontouchmove`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontouchmove"))]
    pub fn ontouchmove(&self, feature: crate::web::sys::features::DocumentOntouchmove) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.ontouchmove`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontouchmove"))]
    pub fn set_ontouchmove(
        &self,
        feature: crate::web::sys::features::DocumentOntouchmove,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.ontouchcancel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontouchcancel"))]
    pub fn ontouchcancel(
        &self,
        feature: crate::web::sys::features::DocumentOntouchcancel,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.ontouchcancel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontouchcancel"))]
    pub fn set_ontouchcancel(
        &self,
        feature: crate::web::sys::features::DocumentOntouchcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
