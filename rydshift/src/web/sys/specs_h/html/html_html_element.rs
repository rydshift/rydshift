// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLHtmlElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLHtmlElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLHtmlElement"))]
pub struct HtmlHtmlElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlHtmlElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlHtmlElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlHtmlElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlHtmlElement {}

impl Handle for HtmlHtmlElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlHtmlElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLHtmlElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlHtmlElement {
    /// `HTMLHtmlElement.version`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHtmlElement.version`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "version"))]
    pub fn version(&self) -> String {
        match self.absent {}
    }

    /// `HTMLHtmlElement.version`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHtmlElement.version`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "version"))]
    pub fn set_version(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLHeadElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLHeadElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLHeadElement"))]
pub struct HtmlHeadElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlHeadElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlHeadElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlHeadElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlHeadElement {}

impl Handle for HtmlHeadElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlHeadElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLHeadElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `HTMLTitleElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTitleElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLTitleElement"))]
pub struct HtmlTitleElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTitleElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTitleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTitleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTitleElement {}

impl Handle for HtmlTitleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTitleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLTitleElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlTitleElement {
    /// `HTMLTitleElement.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text", throws))]
    pub fn text(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `HTMLTitleElement.text`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "text", throws))]
    pub fn set_text(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }
}
