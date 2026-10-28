// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLTableElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTableElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLTableElement"))]
pub struct HtmlTableElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTableElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTableElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTableElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTableElement {}

impl Handle for HtmlTableElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTableElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLTableElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlTableElement {
    /// `HTMLTableElement.caption`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "caption"))]
    pub fn caption(&self) -> Option<HtmlTableCaptionElement> {
        match self.absent {}
    }

    /// `HTMLTableElement.caption`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "caption"))]
    pub fn set_caption(&self, value: Option<&HtmlTableCaptionElement>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableElement.createCaption`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createCaption"))]
    pub fn create_caption(&self) -> HtmlTableCaptionElement {
        match self.absent {}
    }

    /// `HTMLTableElement.deleteCaption`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteCaption"))]
    pub fn delete_caption(&self) {
        match self.absent {}
    }

    /// `HTMLTableElement.tHead`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tHead"))]
    pub fn t_head(&self) -> Option<HtmlTableSectionElement> {
        match self.absent {}
    }

    /// `HTMLTableElement.tHead`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "tHead", throws))]
    pub fn set_t_head(
        &self,
        value: Option<&HtmlTableSectionElement>,
    ) -> Result<(), HierarchyRequestError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTableElement.createTHead`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTHead"))]
    pub fn create_t_head(&self) -> HtmlTableSectionElement {
        match self.absent {}
    }

    /// `HTMLTableElement.deleteTHead`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteTHead"))]
    pub fn delete_t_head(&self) {
        match self.absent {}
    }

    /// `HTMLTableElement.tFoot`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tFoot"))]
    pub fn t_foot(&self) -> Option<HtmlTableSectionElement> {
        match self.absent {}
    }

    /// `HTMLTableElement.tFoot`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "tFoot", throws))]
    pub fn set_t_foot(
        &self,
        value: Option<&HtmlTableSectionElement>,
    ) -> Result<(), HierarchyRequestError> {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlTableElement {
    /// `HTMLTableElement.createTFoot`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTFoot"))]
    pub fn create_t_foot(&self) -> HtmlTableSectionElement {
        match self.absent {}
    }

    /// `HTMLTableElement.deleteTFoot`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteTFoot"))]
    pub fn delete_t_foot(&self) {
        match self.absent {}
    }

    /// `HTMLTableElement.tBodies`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tBodies"))]
    pub fn t_bodies(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `HTMLTableElement.createTBody`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTBody"))]
    pub fn create_t_body(&self) -> HtmlTableSectionElement {
        match self.absent {}
    }

    /// `HTMLTableElement.rows`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rows"))]
    pub fn rows(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `HTMLTableElement.insertRow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertRow", throws))]
    pub fn insert_row(&self) -> Result<HtmlTableRowElement, IndexSizeError> {
        match self.absent {}
    }

    /// `HTMLTableElement.insertRow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertRow", throws))]
    pub fn insert_row_with_index(&self, index: i32) -> Result<HtmlTableRowElement, IndexSizeError> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLTableElement.deleteRow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteRow", throws))]
    pub fn delete_row(&self, index: i32) -> Result<(), IndexSizeError> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLTableElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTableElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTableElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
