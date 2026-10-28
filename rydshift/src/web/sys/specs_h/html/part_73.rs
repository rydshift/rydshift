// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTableCellElement {
    /// `HTMLTableCellElement.ch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.ch`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ch"))]
    pub fn set_ch(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.chOff`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.chOff`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "chOff"))]
    pub fn ch_off(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.chOff`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.chOff`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "chOff"))]
    pub fn set_ch_off(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.noWrap`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.noWrap`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "noWrap"))]
    pub fn no_wrap(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTableCellElement.noWrap`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.noWrap`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "noWrap"))]
    pub fn set_no_wrap(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.vAlign`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.vAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vAlign"))]
    pub fn v_align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.vAlign`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.vAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vAlign"))]
    pub fn set_v_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableCellElement.bgColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bgColor"))]
    pub fn bg_color(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableCellElement.bgColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableCellElement.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "bgColor"))]
    pub fn set_bg_color(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLFormElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLFormElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLFormElement"))]
pub struct HtmlFormElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlFormElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlFormElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlFormElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlFormElement {}

impl Handle for HtmlFormElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlFormElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLFormElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
