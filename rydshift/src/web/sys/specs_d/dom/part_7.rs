// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Node {
    /// `Node.cloneNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cloneNode", throws))]
    pub fn clone_node(&self) -> Result<Node, NodeCloneNodeError> {
        match self.absent {}
    }

    /// `Node.cloneNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cloneNode", throws))]
    pub fn clone_node_with_subtree(&self, subtree: bool) -> Result<Node, NodeCloneNodeError> {
        let _ = subtree;
        match self.absent {}
    }

    /// `Node.isEqualNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isEqualNode"))]
    pub fn is_equal_node(&self, other_node: Option<&Node>) -> bool {
        let _ = other_node;
        match self.absent {}
    }

    /// `Node.isSameNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isSameNode"))]
    pub fn is_same_node(&self, other_node: Option<&Node>) -> bool {
        let _ = other_node;
        match self.absent {}
    }

    /// `Node.compareDocumentPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compareDocumentPosition"))]
    pub fn compare_document_position(&self, other: &Node) -> u16 {
        let _ = other;
        match self.absent {}
    }

    /// `Node.contains`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "contains"))]
    pub fn contains(&self, other: Option<&Node>) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Node.lookupPrefix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "lookupPrefix"))]
    pub fn lookup_prefix(&self, namespace: Option<&str>) -> Option<String> {
        let _ = namespace;
        match self.absent {}
    }

    /// `Node.lookupNamespaceURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "lookupNamespaceURI"))]
    pub fn lookup_namespace_uri(&self, prefix: Option<&str>) -> Option<String> {
        let _ = prefix;
        match self.absent {}
    }

    /// `Node.isDefaultNamespace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isDefaultNamespace"))]
    pub fn is_default_namespace(&self, namespace: Option<&str>) -> bool {
        let _ = namespace;
        match self.absent {}
    }

    /// `Node.insertBefore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertBefore", throws))]
    pub fn insert_before(&self, node: &Node, child: Option<&Node>) -> Result<Node, JsError> {
        let _ = (node, child);
        match self.absent {}
    }
}

impl Node {
    /// `Node.appendChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "appendChild", throws))]
    pub fn append_child(&self, node: &Node) -> Result<Node, JsError> {
        let _ = node;
        match self.absent {}
    }

    /// `Node.replaceChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceChild", throws))]
    pub fn replace_child(&self, node: &Node, child: &Node) -> Result<Node, JsError> {
        let _ = (node, child);
        match self.absent {}
    }

    /// `Node.removeChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeChild", throws))]
    pub fn remove_child(&self, child: &Node) -> Result<Node, JsError> {
        let _ = child;
        match self.absent {}
    }
}

impl Node {
    /// `Node.ELEMENT_NODE`.
    pub const ELEMENT_NODE: u16 = 1;

    /// `Node.ATTRIBUTE_NODE`.
    pub const ATTRIBUTE_NODE: u16 = 2;

    /// `Node.TEXT_NODE`.
    pub const TEXT_NODE: u16 = 3;

    /// `Node.CDATA_SECTION_NODE`.
    pub const CDATA_SECTION_NODE: u16 = 4;

    /// `Node.ENTITY_REFERENCE_NODE`.
    pub const ENTITY_REFERENCE_NODE: u16 = 5;

    /// `Node.ENTITY_NODE`.
    pub const ENTITY_NODE: u16 = 6;

    /// `Node.PROCESSING_INSTRUCTION_NODE`.
    pub const PROCESSING_INSTRUCTION_NODE: u16 = 7;

    /// `Node.COMMENT_NODE`.
    pub const COMMENT_NODE: u16 = 8;

    /// `Node.DOCUMENT_NODE`.
    pub const DOCUMENT_NODE: u16 = 9;

    /// `Node.DOCUMENT_TYPE_NODE`.
    pub const DOCUMENT_TYPE_NODE: u16 = 10;

    /// `Node.DOCUMENT_FRAGMENT_NODE`.
    pub const DOCUMENT_FRAGMENT_NODE: u16 = 11;

    /// `Node.NOTATION_NODE`.
    pub const NOTATION_NODE: u16 = 12;

    /// `Node.DOCUMENT_POSITION_DISCONNECTED`.
    pub const DOCUMENT_POSITION_DISCONNECTED: u16 = 0x01;

    /// `Node.DOCUMENT_POSITION_PRECEDING`.
    pub const DOCUMENT_POSITION_PRECEDING: u16 = 0x02;

    /// `Node.DOCUMENT_POSITION_FOLLOWING`.
    pub const DOCUMENT_POSITION_FOLLOWING: u16 = 0x04;

    /// `Node.DOCUMENT_POSITION_CONTAINS`.
    pub const DOCUMENT_POSITION_CONTAINS: u16 = 0x08;

    /// `Node.DOCUMENT_POSITION_CONTAINED_BY`.
    pub const DOCUMENT_POSITION_CONTAINED_BY: u16 = 0x10;

    /// `Node.DOCUMENT_POSITION_IMPLEMENTATION_SPECIFIC`.
    pub const DOCUMENT_POSITION_IMPLEMENTATION_SPECIFIC: u16 = 0x20;
}

/// `Document`: [MDN](https://developer.mozilla.org/docs/Web/API/Document).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Document"))]
pub struct Document {
    pub(in crate::web::sys) parent: Node,
}

impl std::ops::Deref for Document {
    type Target = Node;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Node {
        &self.parent
    }
}

impl Clone for Document {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Document {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Document {}

impl Handle for Document {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Document {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Document"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
