// What `selection-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MathMlElement {
    /// `MathMLElement.onselectstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onselectstart"))]
    pub fn onselectstart(&self, feature: crate::features::MathMlElementOnselectstart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.onselectstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onselectstart"))]
    pub fn set_onselectstart(
        &self,
        feature: crate::features::MathMlElementOnselectstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.onselectstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onselectstart"))]
    pub fn onselectstart(&self, feature: crate::features::HtmlElementOnselectstart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onselectstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onselectstart"))]
    pub fn set_onselectstart(
        &self,
        feature: crate::features::HtmlElementOnselectstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Window {
    /// `Window.getSelection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getSelection", throws))]
    pub fn get_selection(&self) -> Result<Option<Selection>, JsError> {
        match self.absent {}
    }
}

/// The dictionary `GetComposedRangesOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GetComposedRangesOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "shadowRoots"))]
    pub shadow_roots: Option<Vec<ShadowRoot>>,
}
