// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlEmbedElement {
    /// `HTMLEmbedElement.src`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.src`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLEmbedElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLEmbedElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLEmbedElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLEmbedElement.getSVGDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSVGDocument", throws))]
    pub fn get_svg_document(&self) -> Result<Option<Document>, JsError> {
        match self.absent {}
    }

    /// `HTMLEmbedElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self, feature: crate::web::sys::features::HtmlEmbedElementAlign) -> String {
        let _ = feature;
        match self.absent {}
    }
}

impl HtmlEmbedElement {
    /// `HTMLEmbedElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(
        &self,
        feature: crate::web::sys::features::HtmlEmbedElementAlign,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLEmbedElement.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLEmbedElement.name`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLObjectElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLObjectElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLObjectElement"))]
pub struct HtmlObjectElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlObjectElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlObjectElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlObjectElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlObjectElement {}

impl Handle for HtmlObjectElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlObjectElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLObjectElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
