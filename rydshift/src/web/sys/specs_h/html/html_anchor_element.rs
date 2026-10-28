// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLAnchorElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLAnchorElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLAnchorElement"))]
pub struct HtmlAnchorElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlAnchorElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlAnchorElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlAnchorElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlAnchorElement {}

impl Handle for HtmlAnchorElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlAnchorElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLAnchorElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlAnchorElement {
    /// `HTMLAnchorElement.download`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "download"))]
    pub fn download(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.download`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "download"))]
    pub fn set_download(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.ping`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.ping`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ping"))]
    pub fn ping(&self, feature: crate::web::sys::features::HtmlAnchorElementPing) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLAnchorElement.ping`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.ping`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ping"))]
    pub fn set_ping(&self, feature: crate::web::sys::features::HtmlAnchorElementPing, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLAnchorElement.rel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rel"))]
    pub fn rel(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.rel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "rel"))]
    pub fn set_rel(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.relList`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "relList"))]
    pub fn rel_list(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLAnchorElement.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text", throws))]
    pub fn text(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `HTMLAnchorElement.text`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "text", throws))]
    pub fn set_text(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> String {
        match self.absent {}
    }
}
