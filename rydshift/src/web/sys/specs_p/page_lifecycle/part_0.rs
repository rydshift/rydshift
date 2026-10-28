// What `page-lifecycle` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.onfreeze`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.freeze_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onfreeze"))]
    pub fn onfreeze(&self, feature: crate::web::sys::features::DocumentOnfreeze) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onfreeze`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.freeze_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onfreeze"))]
    pub fn set_onfreeze(
        &self,
        feature: crate::web::sys::features::DocumentOnfreeze,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onresume`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.resume_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onresume"))]
    pub fn onresume(&self, feature: crate::web::sys::features::DocumentOnresume) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onresume`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.resume_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onresume"))]
    pub fn set_onresume(
        &self,
        feature: crate::web::sys::features::DocumentOnresume,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.wasDiscarded`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.wasDiscarded`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "wasDiscarded"))]
    pub fn was_discarded(&self, feature: crate::web::sys::features::DocumentWasDiscarded) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
