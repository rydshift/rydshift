// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLDirectoryElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLDirectoryElement).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDirectoryElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLDirectoryElement"))]
pub struct HtmlDirectoryElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlDirectoryElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlDirectoryElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlDirectoryElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlDirectoryElement {}

impl Handle for HtmlDirectoryElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlDirectoryElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLDirectoryElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlDirectoryElement {
    /// `HTMLDirectoryElement.compact`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDirectoryElement.compact`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "compact"))]
    pub fn compact(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLDirectoryElement.compact`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDirectoryElement.compact`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "compact"))]
    pub fn set_compact(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLFontElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLFontElement).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFontElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLFontElement"))]
pub struct HtmlFontElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlFontElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlFontElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlFontElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlFontElement {}

impl Handle for HtmlFontElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlFontElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLFontElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlFontElement {
    /// `HTMLFontElement.color`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFontElement.color`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "color"))]
    pub fn color(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFontElement.color`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFontElement.color`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "color"))]
    pub fn set_color(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFontElement.face`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFontElement.face`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "face"))]
    pub fn face(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFontElement.face`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFontElement.face`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "face"))]
    pub fn set_face(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFontElement.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFontElement.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFontElement.size`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFontElement.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "size"))]
    pub fn set_size(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
