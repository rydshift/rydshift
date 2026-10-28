// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.nextElementSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nextElementSibling"))]
    pub fn next_element_sibling(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Element.before`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "before", throws, variadic))]
    pub fn before(&self, nodes: &[NodeOrString]) -> Result<(), ElementBeforeError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Element.after`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "after", throws, variadic))]
    pub fn after(&self, nodes: &[NodeOrString]) -> Result<(), ElementAfterError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Element.replaceWith`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceWith", throws, variadic))]
    pub fn replace_with(&self, nodes: &[NodeOrString]) -> Result<(), ElementReplaceWithError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Element.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "remove"))]
    pub fn remove(&self) {
        match self.absent {}
    }

    /// `Element.assignedSlot`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "assignedSlot"))]
    pub fn assigned_slot(&self) -> Option<HtmlSlotElement> {
        match self.absent {}
    }
}

/// `NamedNodeMap`: [MDN](https://developer.mozilla.org/docs/Web/API/NamedNodeMap).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NamedNodeMap"))]
pub struct NamedNodeMap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NamedNodeMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NamedNodeMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NamedNodeMap {}

impl Handle for NamedNodeMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NamedNodeMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NamedNodeMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NamedNodeMap {
    /// `NamedNodeMap.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `NamedNodeMap.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<Attr> {
        let _ = index;
        match self.absent {}
    }

    /// `NamedNodeMap.getNamedItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getNamedItem"))]
    pub fn get_named_item(&self, qualified_name: &str) -> Option<Attr> {
        let _ = qualified_name;
        match self.absent {}
    }

    /// `NamedNodeMap.getNamedItemNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getNamedItemNS"))]
    pub fn get_named_item_ns(&self, namespace: Option<&str>, local_name: &str) -> Option<Attr> {
        let _ = (namespace, local_name);
        match self.absent {}
    }

    /// `NamedNodeMap.setNamedItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setNamedItem", throws))]
    pub fn set_named_item(&self, attr: &Attr) -> Result<Option<Attr>, JsError> {
        let _ = attr;
        match self.absent {}
    }

    /// `NamedNodeMap.setNamedItemNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setNamedItemNS", throws))]
    pub fn set_named_item_ns(&self, attr: &Attr) -> Result<Option<Attr>, JsError> {
        let _ = attr;
        match self.absent {}
    }

    /// `NamedNodeMap.removeNamedItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeNamedItem", throws))]
    pub fn remove_named_item(&self, qualified_name: &str) -> Result<Attr, NotFoundError> {
        let _ = qualified_name;
        match self.absent {}
    }

    /// `NamedNodeMap.removeNamedItemNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeNamedItemNS", throws))]
    pub fn remove_named_item_ns(
        &self,
        namespace: Option<&str>,
        local_name: &str,
    ) -> Result<Attr, NotFoundError> {
        let _ = (namespace, local_name);
        match self.absent {}
    }
}

/// `Attr`: [MDN](https://developer.mozilla.org/docs/Web/API/Attr).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Attr"))]
pub struct Attr {
    pub(in crate::web::sys) parent: Node,
}

impl std::ops::Deref for Attr {
    type Target = Node;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Node {
        &self.parent
    }
}

impl Clone for Attr {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Attr {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Attr {}

impl Handle for Attr {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Attr {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Attr"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
