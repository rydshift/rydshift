// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmliFrameElement {
    /// `HTMLIFrameElement.marginHeight`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.marginHeight`).
    #[cfg_attr(rydshift, rydshift::web(setter = "marginHeight"))]
    pub fn set_margin_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.marginWidth`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.marginWidth`).
    #[cfg_attr(rydshift, rydshift::web(getter = "marginWidth"))]
    pub fn margin_width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.marginWidth`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.marginWidth`).
    #[cfg_attr(rydshift, rydshift::web(setter = "marginWidth"))]
    pub fn set_margin_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLEmbedElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLEmbedElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::web(interface = "HTMLEmbedElement"))]
pub struct HtmlEmbedElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlEmbedElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlEmbedElement {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlEmbedElement {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlEmbedElement {}

impl Handle for HtmlEmbedElement {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlEmbedElement {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "HTMLEmbedElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlEmbedElement {
    /// `HTMLEmbedElement.src`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.src`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLEmbedElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLEmbedElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLEmbedElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "height"))]
    pub fn height(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "height"))]
    pub fn set_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLEmbedElement.getSVGDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "getSVGDocument", throws))]
    pub fn get_svg_document(&self) -> Result<Option<Document>, JsError> {
        match self.absent {}
    }

    /// `HTMLEmbedElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.align`).
    #[cfg_attr(rydshift, rydshift::web(getter = "align"))]
    pub fn align(&self, feature: crate::features::HtmlEmbedElementAlign) -> String {
        let _ = feature;
        match self.absent {}
    }
}

impl HtmlEmbedElement {
    /// `HTMLEmbedElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.align`).
    #[cfg_attr(rydshift, rydshift::web(setter = "align"))]
    pub fn set_align(&self, feature: crate::features::HtmlEmbedElementAlign, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLEmbedElement.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.name`).
    #[cfg_attr(rydshift, rydshift::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.name`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.name`).
    #[cfg_attr(rydshift, rydshift::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
