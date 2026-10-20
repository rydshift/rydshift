// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLElement"))]
pub struct HtmlElement {
    pub(in crate::sys) parent: Element,
}

impl std::ops::Deref for HtmlElement {
    type Target = Element;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Element {
        &self.parent
    }
}

impl Clone for HtmlElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlElement {}

impl Handle for HtmlElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlElement {
    /// `HTMLElement.title`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.title`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "title"))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.lang`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "lang"))]
    pub fn lang(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.lang`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "lang"))]
    pub fn set_lang(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.translate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "translate"))]
    pub fn translate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLElement.translate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "translate"))]
    pub fn set_translate(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.dir`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "dir"))]
    pub fn dir(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.dir`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "dir"))]
    pub fn set_dir(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.hidden`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "hidden"))]
    pub fn hidden(&self) -> Option<BooleanOrUnrestrictedDoubleOrString> {
        match self.absent {}
    }

    /// `HTMLElement.hidden`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "hidden"))]
    pub fn set_hidden(&self, value: Option<BooleanOrUnrestrictedDoubleOrString>) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.inert`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "inert"))]
    pub fn inert(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLElement.inert`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "inert"))]
    pub fn set_inert(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.click`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "click"))]
    pub fn click(&self) {
        match self.absent {}
    }

    /// `HTMLElement.accessKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "accessKey"))]
    pub fn access_key(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.accessKey`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "accessKey"))]
    pub fn set_access_key(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.accessKeyLabel`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.accessKeyLabel`).
    #[cfg_attr(rydshift, rydshift::host(getter = "accessKeyLabel"))]
    pub fn access_key_label(&self, feature: crate::features::HtmlElementAccessKeyLabel) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.draggable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "draggable"))]
    pub fn draggable(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLElement.draggable`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "draggable"))]
    pub fn set_draggable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.spellcheck`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "spellcheck"))]
    pub fn spellcheck(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLElement.spellcheck`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "spellcheck"))]
    pub fn set_spellcheck(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
