// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MutationRecord`: [MDN](https://developer.mozilla.org/docs/Web/API/MutationRecord).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MutationRecord"))]
pub struct MutationRecord {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MutationRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MutationRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MutationRecord {}

impl Handle for MutationRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MutationRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MutationRecord"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MutationRecord {
    /// `MutationRecord.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `MutationRecord.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> Node {
        match self.absent {}
    }

    /// `MutationRecord.addedNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "addedNodes"))]
    pub fn added_nodes(&self) -> NodeList {
        match self.absent {}
    }

    /// `MutationRecord.removedNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "removedNodes"))]
    pub fn removed_nodes(&self) -> NodeList {
        match self.absent {}
    }

    /// `MutationRecord.previousSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "previousSibling"))]
    pub fn previous_sibling(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `MutationRecord.nextSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nextSibling"))]
    pub fn next_sibling(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `MutationRecord.attributeName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "attributeName"))]
    pub fn attribute_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `MutationRecord.attributeNamespace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "attributeNamespace"))]
    pub fn attribute_namespace(&self) -> Option<String> {
        match self.absent {}
    }

    /// `MutationRecord.oldValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oldValue"))]
    pub fn old_value(&self) -> Option<String> {
        match self.absent {}
    }
}

/// `Node`: [MDN](https://developer.mozilla.org/docs/Web/API/Node).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Node"))]
pub struct Node {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Node {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Node {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Node {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Node {}

impl Handle for Node {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Node {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Node"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
