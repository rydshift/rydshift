// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmliFrameElement {
    /// `HTMLIFrameElement.getSVGDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSVGDocument", throws))]
    pub fn get_svg_document(&self) -> Result<Option<Document>, JsError> {
        match self.absent {}
    }

    /// `HTMLIFrameElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.scrolling`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.scrolling`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrolling"))]
    pub fn scrolling(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.scrolling`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.scrolling`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "scrolling"))]
    pub fn set_scrolling(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.frameBorder`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.frameBorder`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frameBorder"))]
    pub fn frame_border(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.frameBorder`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.frameBorder`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "frameBorder"))]
    pub fn set_frame_border(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.longDesc`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.longDesc`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "longDesc"))]
    pub fn long_desc(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.longDesc`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.longDesc`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "longDesc"))]
    pub fn set_long_desc(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.marginHeight`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.marginHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "marginHeight"))]
    pub fn margin_height(&self) -> String {
        match self.absent {}
    }
}

impl HtmliFrameElement {
    /// `HTMLIFrameElement.marginHeight`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.marginHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "marginHeight"))]
    pub fn set_margin_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.marginWidth`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.marginWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "marginWidth"))]
    pub fn margin_width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.marginWidth`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.marginWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "marginWidth"))]
    pub fn set_margin_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLEmbedElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLEmbedElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLEmbedElement"))]
pub struct HtmlEmbedElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlEmbedElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlEmbedElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlEmbedElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlEmbedElement {}

impl Handle for HtmlEmbedElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlEmbedElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLEmbedElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
