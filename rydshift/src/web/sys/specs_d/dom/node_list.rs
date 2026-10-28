// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `NodeList`: [MDN](https://developer.mozilla.org/docs/Web/API/NodeList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NodeList"))]
pub struct NodeList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NodeList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NodeList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NodeList {}

impl Handle for NodeList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NodeList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NodeList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NodeList {
    /// `NodeList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<Node> {
        let _ = index;
        match self.absent {}
    }

    /// `NodeList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `NodeList.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<Node> {
        match self.absent {}
    }
}

/// `HTMLCollection`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLCollection).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLCollection"))]
pub struct HtmlCollection {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for HtmlCollection {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlCollection {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlCollection {}

impl Handle for HtmlCollection {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlCollection {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLCollection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlCollection {
    /// `HTMLCollection.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLCollection.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<Element> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLCollection.namedItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "namedItem"))]
    pub fn named_item(&self, name: &str) -> Option<Element> {
        let _ = name;
        match self.absent {}
    }
}

/// `MutationObserver`: [MDN](https://developer.mozilla.org/docs/Web/API/MutationObserver).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MutationObserver"))]
pub struct MutationObserver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MutationObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MutationObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MutationObserver {}

impl Handle for MutationObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MutationObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MutationObserver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MutationObserver {
    /// `new MutationObserver(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MutationObserver", throws))]
    pub fn new(scope: &Window, callback: &JsFunction) -> Result<MutationObserver, JsError> {
        let _ = callback;
        match scope.absent {}
    }

    /// `MutationObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe", throws))]
    pub fn observe(&self, target: &Node) -> Result<(), JsError> {
        let _ = target;
        match self.absent {}
    }

    /// `MutationObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe", throws))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect"))]
    pub fn disconnect(&self) {
        match self.absent {}
    }

    /// `MutationObserver.takeRecords`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "takeRecords"))]
    pub fn take_records(&self) -> Vec<MutationRecord> {
        match self.absent {}
    }
}
