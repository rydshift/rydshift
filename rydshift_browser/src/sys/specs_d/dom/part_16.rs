// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Attr {
    /// `Attr.namespaceURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "namespaceURI"))]
    pub fn namespace_uri(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Attr.prefix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "prefix"))]
    pub fn prefix(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Attr.localName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "localName"))]
    pub fn local_name(&self) -> String {
        match self.absent {}
    }

    /// `Attr.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Attr.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `Attr.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Attr.ownerElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "ownerElement"))]
    pub fn owner_element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Attr.specified`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Attr.specified`).
    #[cfg_attr(rydshift, rydshift::web(getter = "specified"))]
    pub fn specified(&self) -> bool {
        match self.absent {}
    }
}

/// `CharacterData`: [MDN](https://developer.mozilla.org/docs/Web/API/CharacterData).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::web(interface = "CharacterData"))]
pub struct CharacterData {
    pub(in crate::sys) parent: Node,
}

impl std::ops::Deref for CharacterData {
    type Target = Node;

    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn deref(&self) -> &Node {
        &self.parent
    }
}

impl Clone for CharacterData {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CharacterData {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CharacterData {}

impl Handle for CharacterData {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CharacterData {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "CharacterData"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CharacterData {
    /// `CharacterData.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "data"))]
    pub fn data(&self) -> String {
        match self.absent {}
    }

    /// `CharacterData.data`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "data"))]
    pub fn set_data(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CharacterData.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `CharacterData.substringData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "substringData", throws))]
    pub fn substring_data(&self, offset: u32, count: u32) -> Result<String, JsError> {
        let _ = (offset, count);
        match self.absent {}
    }

    /// `CharacterData.appendData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "appendData", throws))]
    pub fn append_data(&self, data: &str) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `CharacterData.insertData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "insertData", throws))]
    pub fn insert_data(&self, offset: u32, data: &str) -> Result<(), JsError> {
        let _ = (offset, data);
        match self.absent {}
    }

    /// `CharacterData.deleteData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "deleteData", throws))]
    pub fn delete_data(&self, offset: u32, count: u32) -> Result<(), JsError> {
        let _ = (offset, count);
        match self.absent {}
    }

    /// `CharacterData.replaceData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "replaceData", throws))]
    pub fn replace_data(&self, offset: u32, count: u32, data: &str) -> Result<(), JsError> {
        let _ = (offset, count, data);
        match self.absent {}
    }

    /// `CharacterData.previousElementSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "previousElementSibling"))]
    pub fn previous_element_sibling(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `CharacterData.nextElementSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "nextElementSibling"))]
    pub fn next_element_sibling(&self) -> Option<Element> {
        match self.absent {}
    }
}
