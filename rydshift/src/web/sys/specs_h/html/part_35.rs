// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlPreElement {
    /// `HTMLPreElement.width`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLPreElement.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLPreElement.width`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLPreElement.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLQuoteElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLQuoteElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLQuoteElement"))]
pub struct HtmlQuoteElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlQuoteElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlQuoteElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlQuoteElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlQuoteElement {}

impl Handle for HtmlQuoteElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlQuoteElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLQuoteElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlQuoteElement {
    /// `HTMLQuoteElement.cite`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cite"))]
    pub fn cite(&self) -> String {
        match self.absent {}
    }

    /// `HTMLQuoteElement.cite`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "cite"))]
    pub fn set_cite(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLOListElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLOListElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLOListElement"))]
pub struct HtmloListElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmloListElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmloListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmloListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmloListElement {}

impl Handle for HtmloListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmloListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLOListElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmloListElement {
    /// `HTMLOListElement.reversed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reversed"))]
    pub fn reversed(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOListElement.reversed`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "reversed"))]
    pub fn set_reversed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOListElement.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "start"))]
    pub fn start(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLOListElement.start`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "start"))]
    pub fn set_start(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOListElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOListElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOListElement.compact`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLOListElement.compact`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "compact"))]
    pub fn compact(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOListElement.compact`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLOListElement.compact`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "compact"))]
    pub fn set_compact(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
