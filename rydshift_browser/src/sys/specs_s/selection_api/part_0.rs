// What `selection-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.onselectstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onselectstart"))]
    pub fn onselectstart(&self, feature: crate::features::SvgElementOnselectstart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onselectstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onselectstart"))]
    pub fn set_onselectstart(
        &self,
        feature: crate::features::SvgElementOnselectstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Document {
    /// `Document.getSelection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getSelection", throws))]
    pub fn get_selection(&self) -> Result<Option<Selection>, JsError> {
        match self.absent {}
    }

    /// `Document.onselectstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onselectstart"))]
    pub fn onselectstart(&self, feature: crate::features::DocumentOnselectstart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onselectstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onselectstart"))]
    pub fn set_onselectstart(
        &self,
        feature: crate::features::DocumentOnselectstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onselectionchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onselectionchange"))]
    pub fn onselectionchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onselectionchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onselectionchange"))]
    pub fn set_onselectionchange(&self, value: Option<&JsFunction>) {
        let _ = value;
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

/// `Selection`: [MDN](https://developer.mozilla.org/docs/Web/API/Selection).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Selection"))]
pub struct Selection {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Selection {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Selection {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Selection {}

impl Handle for Selection {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Selection {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Selection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
