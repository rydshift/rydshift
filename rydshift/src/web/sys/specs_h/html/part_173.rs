// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlFrameSetElement {
    /// `HTMLFrameSetElement.onpopstate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpopstate"))]
    pub fn onpopstate(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpopstate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpopstate"))]
    pub fn set_onpopstate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onrejectionhandled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onrejectionhandled"))]
    pub fn onrejectionhandled(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onrejectionhandled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onrejectionhandled"))]
    pub fn set_onrejectionhandled(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onstorage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstorage"))]
    pub fn onstorage(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onstorage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstorage"))]
    pub fn set_onstorage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onunhandledrejection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onunhandledrejection"))]
    pub fn onunhandledrejection(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onunhandledrejection`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onunhandledrejection"))]
    pub fn set_onunhandledrejection(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onunload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onunload"))]
    pub fn onunload(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onunload`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onunload"))]
    pub fn set_onunload(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLFrameElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLFrameElement).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLFrameElement"))]
pub struct HtmlFrameElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlFrameElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlFrameElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlFrameElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlFrameElement {}

impl Handle for HtmlFrameElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlFrameElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLFrameElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
