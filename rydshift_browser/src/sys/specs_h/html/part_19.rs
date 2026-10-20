// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RadioNodeList {
    /// `RadioNodeList.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `RadioNodeList.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLOptionsCollection`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLOptionsCollection).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLOptionsCollection"))]
pub struct HtmlOptionsCollection {
    pub(in crate::sys) parent: HtmlCollection,
}

impl std::ops::Deref for HtmlOptionsCollection {
    type Target = HtmlCollection;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlCollection {
        &self.parent
    }
}

impl Clone for HtmlOptionsCollection {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlOptionsCollection {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlOptionsCollection {}

impl Handle for HtmlOptionsCollection {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlOptionsCollection {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLOptionsCollection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlOptionsCollection {
    /// `HTMLOptionsCollection.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLOptionsCollection.length`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "length", throws))]
    pub fn set_length(&self, value: u32) -> Result<(), HtmlOptionsCollectionSetLengthError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionsCollection.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "add", throws))]
    pub fn add(
        &self,
        element: HtmlOptionElementOrHtmlOptGroupElement,
    ) -> Result<(), HtmlOptionsCollectionAddError> {
        let _ = element;
        match self.absent {}
    }

    /// `HTMLOptionsCollection.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "add", throws))]
    pub fn add_with_before(
        &self,
        element: HtmlOptionElementOrHtmlOptGroupElement,
        before: Option<HtmlElementOrLong>,
    ) -> Result<(), HtmlOptionsCollectionAddError> {
        let _ = (element, before);
        match self.absent {}
    }

    /// `HTMLOptionsCollection.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "remove", throws))]
    pub fn remove(&self, index: i32) -> Result<(), JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLOptionsCollection.selectedIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "selectedIndex", throws))]
    pub fn selected_index(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `HTMLOptionsCollection.selectedIndex`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "selectedIndex", throws))]
    pub fn set_selected_index(&self, value: i32) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }
}

/// `DOMStringList`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMStringList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "DOMStringList"))]
pub struct DomStringList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for DomStringList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomStringList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomStringList {}

impl Handle for DomStringList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomStringList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "DOMStringList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DomStringList {
    /// `DOMStringList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `DOMStringList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "item"))]
    pub fn item(&self, index: u32) -> Option<String> {
        let _ = index;
        match self.absent {}
    }

    /// `DOMStringList.contains`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "contains"))]
    pub fn contains(&self, string: &str) -> bool {
        let _ = string;
        match self.absent {}
    }
}
