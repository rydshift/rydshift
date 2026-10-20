// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLScriptElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLScriptElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLScriptElement"))]
pub struct HtmlScriptElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlScriptElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlScriptElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlScriptElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlScriptElement {}

impl Handle for HtmlScriptElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlScriptElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLScriptElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlScriptElement {
    /// `HTMLScriptElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLScriptElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.src`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLScriptElement.src`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.noModule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "noModule"))]
    pub fn no_module(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLScriptElement.noModule`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "noModule"))]
    pub fn set_no_module(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.async`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "async"))]
    pub fn async_(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLScriptElement.async`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "async"))]
    pub fn set_async_(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.defer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "defer"))]
    pub fn defer(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLScriptElement.defer`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "defer"))]
    pub fn set_defer(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
