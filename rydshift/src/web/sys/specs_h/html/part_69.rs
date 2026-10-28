// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTableColElement {
    /// `HTMLTableColElement.span`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "span"))]
    pub fn span(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTableColElement.span`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "span"))]
    pub fn set_span(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableColElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableColElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableColElement.ch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.ch`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ch"))]
    pub fn ch(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableColElement.ch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.ch`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ch"))]
    pub fn set_ch(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableColElement.chOff`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.chOff`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "chOff"))]
    pub fn ch_off(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableColElement.chOff`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.chOff`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "chOff"))]
    pub fn set_ch_off(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableColElement.vAlign`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.vAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vAlign"))]
    pub fn v_align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableColElement.vAlign`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.vAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vAlign"))]
    pub fn set_v_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlTableColElement {
    /// `HTMLTableColElement.width`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableColElement.width`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableColElement.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLTableSectionElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTableSectionElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLTableSectionElement"))]
pub struct HtmlTableSectionElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTableSectionElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTableSectionElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTableSectionElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTableSectionElement {}

impl Handle for HtmlTableSectionElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTableSectionElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLTableSectionElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
