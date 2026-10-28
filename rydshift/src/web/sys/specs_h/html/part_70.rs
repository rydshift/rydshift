// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTableSectionElement {
    /// `HTMLTableSectionElement.rows`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rows"))]
    pub fn rows(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `HTMLTableSectionElement.insertRow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertRow", throws))]
    pub fn insert_row(&self) -> Result<HtmlTableRowElement, HtmlTableSectionElementInsertRowError> {
        match self.absent {}
    }

    /// `HTMLTableSectionElement.insertRow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertRow", throws))]
    pub fn insert_row_with_index(
        &self,
        index: i32,
    ) -> Result<HtmlTableRowElement, HtmlTableSectionElementInsertRowError> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLTableSectionElement.deleteRow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteRow", throws))]
    pub fn delete_row(&self, index: i32) -> Result<(), IndexSizeError> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLTableSectionElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableSectionElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableSectionElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableSectionElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableSectionElement.ch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableSectionElement.ch`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ch"))]
    pub fn ch(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableSectionElement.ch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableSectionElement.ch`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ch"))]
    pub fn set_ch(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableSectionElement.chOff`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableSectionElement.chOff`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "chOff"))]
    pub fn ch_off(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableSectionElement.chOff`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableSectionElement.chOff`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "chOff"))]
    pub fn set_ch_off(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlTableSectionElement {
    /// `HTMLTableSectionElement.vAlign`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableSectionElement.vAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vAlign"))]
    pub fn v_align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableSectionElement.vAlign`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableSectionElement.vAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vAlign"))]
    pub fn set_v_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLTableRowElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTableRowElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLTableRowElement"))]
pub struct HtmlTableRowElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTableRowElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTableRowElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTableRowElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTableRowElement {}

impl Handle for HtmlTableRowElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTableRowElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLTableRowElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
