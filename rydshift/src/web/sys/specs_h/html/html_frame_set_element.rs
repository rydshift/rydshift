// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLFrameSetElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLFrameSetElement).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameSetElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLFrameSetElement"))]
pub struct HtmlFrameSetElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlFrameSetElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlFrameSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlFrameSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlFrameSetElement {}

impl Handle for HtmlFrameSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlFrameSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLFrameSetElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlFrameSetElement {
    /// `HTMLFrameSetElement.cols`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameSetElement.cols`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cols"))]
    pub fn cols(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.cols`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameSetElement.cols`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "cols"))]
    pub fn set_cols(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.rows`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameSetElement.rows`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rows"))]
    pub fn rows(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.rows`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameSetElement.rows`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "rows"))]
    pub fn set_rows(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onafterprint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onafterprint"))]
    pub fn onafterprint(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onafterprint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onafterprint"))]
    pub fn set_onafterprint(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onbeforeprint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeprint"))]
    pub fn onbeforeprint(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onbeforeprint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforeprint"))]
    pub fn set_onbeforeprint(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onbeforeunload`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeunload"))]
    pub fn onbeforeunload(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOnbeforeunload,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onbeforeunload`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforeunload"))]
    pub fn set_onbeforeunload(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOnbeforeunload,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
