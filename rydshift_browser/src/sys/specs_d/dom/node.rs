// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Node`: [MDN](https://developer.mozilla.org/docs/Web/API/Node).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Node"))]
pub struct Node {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for Node {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Node {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Node {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Node {}

impl Handle for Node {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Node {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Node"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Node {
    /// `Node.nodeType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "nodeType"))]
    pub fn node_type(&self) -> u16 {
        match self.absent {}
    }

    /// `Node.nodeName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "nodeName"))]
    pub fn node_name(&self) -> String {
        match self.absent {}
    }

    /// `Node.baseURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "baseURI", throws))]
    pub fn base_uri(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Node.isConnected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "isConnected"))]
    pub fn is_connected(&self) -> bool {
        match self.absent {}
    }

    /// `Node.ownerDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ownerDocument"))]
    pub fn owner_document(&self) -> Option<Document> {
        match self.absent {}
    }

    /// `Node.getRootNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getRootNode"))]
    pub fn get_root_node(&self) -> Node {
        match self.absent {}
    }

    /// `Node.getRootNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getRootNode"))]
    pub fn get_root_node_with_options(&self, options: &GetRootNodeOptions) -> Node {
        let _ = options;
        match self.absent {}
    }

    /// `Node.parentNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "parentNode"))]
    pub fn parent_node(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.parentElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "parentElement"))]
    pub fn parent_element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Node.hasChildNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "hasChildNodes"))]
    pub fn has_child_nodes(&self) -> bool {
        match self.absent {}
    }
}

impl Node {
    /// `Node.childNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "childNodes"))]
    pub fn child_nodes(&self) -> NodeList {
        match self.absent {}
    }

    /// `Node.firstChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "firstChild"))]
    pub fn first_child(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.lastChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "lastChild"))]
    pub fn last_child(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.previousSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "previousSibling"))]
    pub fn previous_sibling(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.nextSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "nextSibling"))]
    pub fn next_sibling(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.nodeValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "nodeValue"))]
    pub fn node_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Node.nodeValue`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "nodeValue", throws))]
    pub fn set_node_value(&self, value: Option<&str>) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Node.textContent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "textContent"))]
    pub fn text_content(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Node.textContent`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "textContent"))]
    pub fn set_text_content(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Node.normalize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "normalize", throws))]
    pub fn normalize(&self) -> Result<(), IndexSizeError> {
        match self.absent {}
    }
}
