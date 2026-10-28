// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `NodeIterator`: [MDN](https://developer.mozilla.org/docs/Web/API/NodeIterator).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NodeIterator"))]
pub struct NodeIterator {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NodeIterator {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NodeIterator {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NodeIterator {}

impl Handle for NodeIterator {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NodeIterator {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NodeIterator"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NodeIterator {
    /// `NodeIterator.root`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "root"))]
    pub fn root(&self) -> Node {
        match self.absent {}
    }

    /// `NodeIterator.referenceNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referenceNode"))]
    pub fn reference_node(&self) -> Node {
        match self.absent {}
    }

    /// `NodeIterator.pointerBeforeReferenceNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pointerBeforeReferenceNode"))]
    pub fn pointer_before_reference_node(&self) -> bool {
        match self.absent {}
    }

    /// `NodeIterator.whatToShow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "whatToShow"))]
    pub fn what_to_show(&self) -> u32 {
        match self.absent {}
    }

    /// `NodeIterator.filter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "filter"))]
    pub fn filter(&self) -> JsValue {
        match self.absent {}
    }

    /// `NodeIterator.nextNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "nextNode", throws))]
    pub fn next_node(&self) -> Result<Option<Node>, JsError> {
        match self.absent {}
    }

    /// `NodeIterator.previousNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "previousNode", throws))]
    pub fn previous_node(&self) -> Result<Option<Node>, JsError> {
        match self.absent {}
    }

    /// `NodeIterator.detach`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NodeIterator.detach`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "detach"))]
    pub fn detach(&self) {
        match self.absent {}
    }
}

/// `TreeWalker`: [MDN](https://developer.mozilla.org/docs/Web/API/TreeWalker).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TreeWalker"))]
pub struct TreeWalker {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TreeWalker {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TreeWalker {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TreeWalker {}

impl Handle for TreeWalker {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TreeWalker {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TreeWalker"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TreeWalker {
    /// `TreeWalker.root`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "root"))]
    pub fn root(&self) -> Node {
        match self.absent {}
    }

    /// `TreeWalker.whatToShow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "whatToShow"))]
    pub fn what_to_show(&self) -> u32 {
        match self.absent {}
    }

    /// `TreeWalker.filter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "filter"))]
    pub fn filter(&self) -> JsValue {
        match self.absent {}
    }

    /// `TreeWalker.currentNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentNode"))]
    pub fn current_node(&self) -> Node {
        match self.absent {}
    }

    /// `TreeWalker.currentNode`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "currentNode"))]
    pub fn set_current_node(&self, value: &Node) {
        let _ = value;
        match self.absent {}
    }

    /// `TreeWalker.parentNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "parentNode", throws))]
    pub fn parent_node(&self) -> Result<Option<Node>, TreeWalkerParentNodeError> {
        match self.absent {}
    }

    /// `TreeWalker.firstChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "firstChild", throws))]
    pub fn first_child(&self) -> Result<Option<Node>, JsError> {
        match self.absent {}
    }

    /// `TreeWalker.lastChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "lastChild", throws))]
    pub fn last_child(&self) -> Result<Option<Node>, JsError> {
        match self.absent {}
    }

    /// `TreeWalker.previousSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "previousSibling", throws))]
    pub fn previous_sibling(&self) -> Result<Option<Node>, JsError> {
        match self.absent {}
    }

    /// `TreeWalker.nextSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "nextSibling", throws))]
    pub fn next_sibling(&self) -> Result<Option<Node>, JsError> {
        match self.absent {}
    }
}
