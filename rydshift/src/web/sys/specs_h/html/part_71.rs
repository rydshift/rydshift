// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTableRowElement {
    /// `HTMLTableRowElement.rowIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rowIndex"))]
    pub fn row_index(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLTableRowElement.sectionRowIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sectionRowIndex"))]
    pub fn section_row_index(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLTableRowElement.cells`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cells"))]
    pub fn cells(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `HTMLTableRowElement.insertCell`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertCell", throws))]
    pub fn insert_cell(&self) -> Result<HtmlTableCellElement, HtmlTableRowElementInsertCellError> {
        match self.absent {}
    }

    /// `HTMLTableRowElement.insertCell`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertCell", throws))]
    pub fn insert_cell_with_index(
        &self,
        index: i32,
    ) -> Result<HtmlTableCellElement, HtmlTableRowElementInsertCellError> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLTableRowElement.deleteCell`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteCell", throws))]
    pub fn delete_cell(&self, index: i32) -> Result<(), IndexSizeError> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLTableRowElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableRowElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableRowElement.ch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.ch`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ch"))]
    pub fn ch(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableRowElement.ch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.ch`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ch"))]
    pub fn set_ch(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlTableRowElement {
    /// `HTMLTableRowElement.chOff`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.chOff`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "chOff"))]
    pub fn ch_off(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableRowElement.chOff`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.chOff`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "chOff"))]
    pub fn set_ch_off(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableRowElement.vAlign`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.vAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vAlign"))]
    pub fn v_align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableRowElement.vAlign`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.vAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vAlign"))]
    pub fn set_v_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableRowElement.bgColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bgColor"))]
    pub fn bg_color(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableRowElement.bgColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableRowElement.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "bgColor"))]
    pub fn set_bg_color(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLTableCellElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTableCellElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLTableCellElement"))]
pub struct HtmlTableCellElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTableCellElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTableCellElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTableCellElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTableCellElement {}

impl Handle for HtmlTableCellElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTableCellElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLTableCellElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
