// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLStyleElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLStyleElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLStyleElement"))]
pub struct HtmlStyleElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlStyleElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlStyleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlStyleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlStyleElement {}

impl Handle for HtmlStyleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlStyleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLStyleElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlStyleElement {
    /// `HTMLStyleElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLStyleElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLStyleElement.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "media"))]
    pub fn media(&self) -> String {
        match self.absent {}
    }

    /// `HTMLStyleElement.media`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "media"))]
    pub fn set_media(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLStyleElement.blocking`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLStyleElement.blocking`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "blocking"))]
    pub fn blocking(
        &self,
        feature: crate::web::sys::features::HtmlStyleElementBlocking,
    ) -> DomTokenList {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLStyleElement.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLStyleElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLStyleElement.type`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLStyleElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLBodyElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLBodyElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLBodyElement"))]
pub struct HtmlBodyElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlBodyElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlBodyElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlBodyElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlBodyElement {}

impl Handle for HtmlBodyElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlBodyElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLBodyElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
