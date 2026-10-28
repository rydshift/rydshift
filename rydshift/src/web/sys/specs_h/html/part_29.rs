// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlLinkElement {
    /// `HTMLLinkElement.charset`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.charset`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "charset"))]
    pub fn set_charset(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.rev`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.rev`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rev"))]
    pub fn rev(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.rev`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.rev`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "rev"))]
    pub fn set_rev(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.target`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.target`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.target`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.target`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "target"))]
    pub fn set_target(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLMetaElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLMetaElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLMetaElement"))]
pub struct HtmlMetaElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlMetaElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlMetaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlMetaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlMetaElement {}

impl Handle for HtmlMetaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlMetaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLMetaElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlMetaElement {
    /// `HTMLMetaElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLMetaElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMetaElement.httpEquiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "httpEquiv"))]
    pub fn http_equiv(&self) -> String {
        match self.absent {}
    }

    /// `HTMLMetaElement.httpEquiv`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "httpEquiv"))]
    pub fn set_http_equiv(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMetaElement.content`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "content"))]
    pub fn content(&self) -> String {
        match self.absent {}
    }

    /// `HTMLMetaElement.content`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "content"))]
    pub fn set_content(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMetaElement.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "media"))]
    pub fn media(&self) -> String {
        match self.absent {}
    }

    /// `HTMLMetaElement.media`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "media"))]
    pub fn set_media(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMetaElement.scheme`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMetaElement.scheme`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scheme"))]
    pub fn scheme(&self) -> String {
        match self.absent {}
    }

    /// `HTMLMetaElement.scheme`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMetaElement.scheme`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "scheme"))]
    pub fn set_scheme(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
