// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlObjectElement {
    /// `HTMLObjectElement.standby`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.standby`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "standby"))]
    pub fn set_standby(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.vspace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.vspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vspace"))]
    pub fn vspace(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLObjectElement.vspace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.vspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vspace"))]
    pub fn set_vspace(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.codeBase`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.codeBase`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "codeBase"))]
    pub fn code_base(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.codeBase`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.codeBase`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "codeBase"))]
    pub fn set_code_base(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.codeType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.codeType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "codeType"))]
    pub fn code_type(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.codeType`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.codeType`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "codeType"))]
    pub fn set_code_type(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.useMap`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.useMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "useMap"))]
    pub fn use_map(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.useMap`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.useMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "useMap"))]
    pub fn set_use_map(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.border`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.border`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "border"))]
    pub fn border(&self) -> String {
        match self.absent {}
    }
}

impl HtmlObjectElement {
    /// `HTMLObjectElement.border`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.border`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "border"))]
    pub fn set_border(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLVideoElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLVideoElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLVideoElement"))]
pub struct HtmlVideoElement {
    pub(in crate::web::sys) parent: HtmlMediaElement,
}

impl std::ops::Deref for HtmlVideoElement {
    type Target = HtmlMediaElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlMediaElement {
        &self.parent
    }
}

impl Clone for HtmlVideoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlVideoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlVideoElement {}

impl Handle for HtmlVideoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlVideoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLVideoElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
