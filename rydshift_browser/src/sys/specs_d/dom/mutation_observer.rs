// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MutationObserver`: [MDN](https://developer.mozilla.org/docs/Web/API/MutationObserver).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "MutationObserver"))]
pub struct MutationObserver {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MutationObserver {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MutationObserver {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MutationObserver {}

impl Handle for MutationObserver {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MutationObserver {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MutationObserver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MutationObserver {
    /// `new MutationObserver(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "MutationObserver", throws))]
    pub fn new(scope: &Window, callback: &JsFunction) -> Result<MutationObserver, JsError> {
        let _ = callback;
        match scope.absent {}
    }

    /// `MutationObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "observe", throws))]
    pub fn observe(&self, target: &Node) -> Result<(), JsError> {
        let _ = target;
        match self.absent {}
    }

    /// `MutationObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "observe", throws))]
    pub fn observe_with_options(
        &self,
        target: &Node,
        options: &MutationObserverInit,
    ) -> Result<(), JsError> {
        let _ = (target, options);
        match self.absent {}
    }

    /// `MutationObserver.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "disconnect"))]
    pub fn disconnect(&self) {
        match self.absent {}
    }

    /// `MutationObserver.takeRecords`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "takeRecords"))]
    pub fn take_records(&self) -> Vec<MutationRecord> {
        match self.absent {}
    }
}

/// `MutationRecord`: [MDN](https://developer.mozilla.org/docs/Web/API/MutationRecord).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "MutationRecord"))]
pub struct MutationRecord {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MutationRecord {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MutationRecord {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MutationRecord {}

impl Handle for MutationRecord {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MutationRecord {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MutationRecord"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MutationRecord {
    /// `MutationRecord.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `MutationRecord.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "target"))]
    pub fn target(&self) -> Node {
        match self.absent {}
    }

    /// `MutationRecord.addedNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "addedNodes"))]
    pub fn added_nodes(&self) -> NodeList {
        match self.absent {}
    }

    /// `MutationRecord.removedNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "removedNodes"))]
    pub fn removed_nodes(&self) -> NodeList {
        match self.absent {}
    }

    /// `MutationRecord.previousSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "previousSibling"))]
    pub fn previous_sibling(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `MutationRecord.nextSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "nextSibling"))]
    pub fn next_sibling(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `MutationRecord.attributeName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "attributeName"))]
    pub fn attribute_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `MutationRecord.attributeNamespace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "attributeNamespace"))]
    pub fn attribute_namespace(&self) -> Option<String> {
        match self.absent {}
    }

    /// `MutationRecord.oldValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oldValue"))]
    pub fn old_value(&self) -> Option<String> {
        match self.absent {}
    }
}
