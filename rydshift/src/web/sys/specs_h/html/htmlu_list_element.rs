// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLUListElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLUListElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLUListElement"))]
pub struct HtmluListElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmluListElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmluListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmluListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmluListElement {}

impl Handle for HtmluListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmluListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLUListElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmluListElement {
    /// `HTMLUListElement.compact`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLUListElement.compact`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "compact"))]
    pub fn compact(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLUListElement.compact`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLUListElement.compact`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "compact"))]
    pub fn set_compact(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLUListElement.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLUListElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLUListElement.type`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLUListElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLMenuElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLMenuElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLMenuElement"))]
pub struct HtmlMenuElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlMenuElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlMenuElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlMenuElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlMenuElement {}

impl Handle for HtmlMenuElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlMenuElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLMenuElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlMenuElement {
    /// `HTMLMenuElement.compact`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMenuElement.compact`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "compact"))]
    pub fn compact(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMenuElement.compact`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMenuElement.compact`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "compact"))]
    pub fn set_compact(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLLIElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLLIElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLLIElement"))]
pub struct HtmlliElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlliElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlliElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlliElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlliElement {}

impl Handle for HtmlliElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlliElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLLIElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
