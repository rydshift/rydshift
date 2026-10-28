// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlAllCollection {
    /// `HTMLAllCollection.length`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self, feature: crate::web::sys::features::HtmlAllCollectionLength) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLAllCollection.namedItem`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection.namedItem`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "namedItem"))]
    pub fn named_item(&self, name: &str) -> Option<HtmlCollectionOrElement> {
        let _ = name;
        match self.absent {}
    }

    /// `HTMLAllCollection.item`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self) -> Option<HtmlCollectionOrElement> {
        match self.absent {}
    }

    /// `HTMLAllCollection.item`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item_with_name_or_index(&self, name_or_index: &str) -> Option<HtmlCollectionOrElement> {
        let _ = name_or_index;
        match self.absent {}
    }
}

/// `HTMLFormControlsCollection`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLFormControlsCollection).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLFormControlsCollection"))]
pub struct HtmlFormControlsCollection {
    pub(in crate::web::sys) parent: HtmlCollection,
}

impl std::ops::Deref for HtmlFormControlsCollection {
    type Target = HtmlCollection;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlCollection {
        &self.parent
    }
}

impl Clone for HtmlFormControlsCollection {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlFormControlsCollection {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlFormControlsCollection {}

impl Handle for HtmlFormControlsCollection {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlFormControlsCollection {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "HTMLFormControlsCollection")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlFormControlsCollection {
    /// `HTMLFormControlsCollection.namedItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "namedItem"))]
    pub fn named_item(&self, name: &str) -> Option<RadioNodeListOrElement> {
        let _ = name;
        match self.absent {}
    }
}

/// `RadioNodeList`: [MDN](https://developer.mozilla.org/docs/Web/API/RadioNodeList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RadioNodeList"))]
pub struct RadioNodeList {
    pub(in crate::web::sys) parent: NodeList,
}

impl std::ops::Deref for RadioNodeList {
    type Target = NodeList;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &NodeList {
        &self.parent
    }
}

impl Clone for RadioNodeList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RadioNodeList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RadioNodeList {}

impl Handle for RadioNodeList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RadioNodeList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RadioNodeList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RadioNodeList {
    /// `RadioNodeList.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `RadioNodeList.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
