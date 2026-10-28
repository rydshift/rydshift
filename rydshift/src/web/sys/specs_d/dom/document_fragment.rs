// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DocumentFragment`: [MDN](https://developer.mozilla.org/docs/Web/API/DocumentFragment).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DocumentFragment"))]
pub struct DocumentFragment {
    pub(in crate::web::sys) parent: Node,
}

impl std::ops::Deref for DocumentFragment {
    type Target = Node;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Node {
        &self.parent
    }
}

impl Clone for DocumentFragment {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DocumentFragment {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DocumentFragment {}

impl Handle for DocumentFragment {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DocumentFragment {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DocumentFragment"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DocumentFragment {
    /// `new DocumentFragment(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DocumentFragment", throws))]
    pub fn new(scope: &Window) -> Result<DocumentFragment, JsError> {
        match scope.absent {}
    }

    /// `DocumentFragment.getElementById`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getElementById"))]
    pub fn get_element_by_id(&self, element_id: &str) -> Option<Element> {
        let _ = element_id;
        match self.absent {}
    }

    /// `DocumentFragment.children`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "children"))]
    pub fn children(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `DocumentFragment.firstElementChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "firstElementChild"))]
    pub fn first_element_child(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `DocumentFragment.lastElementChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastElementChild"))]
    pub fn last_element_child(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `DocumentFragment.childElementCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "childElementCount"))]
    pub fn child_element_count(&self) -> u32 {
        match self.absent {}
    }

    /// `DocumentFragment.prepend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prepend", throws, variadic))]
    pub fn prepend(&self, nodes: &[NodeOrString]) -> Result<(), DocumentFragmentPrependError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `DocumentFragment.append`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append", throws, variadic))]
    pub fn append(&self, nodes: &[NodeOrString]) -> Result<(), DocumentFragmentAppendError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `DocumentFragment.replaceChildren`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "replaceChildren", throws, variadic)
    )]
    pub fn replace_children(
        &self,
        nodes: &[NodeOrString],
    ) -> Result<(), DocumentFragmentReplaceChildrenError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `DocumentFragment.moveBefore`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentFragment.moveBefore`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "moveBefore", throws))]
    pub fn move_before(
        &self,
        feature: crate::web::sys::features::DocumentFragmentMoveBefore,
        node: &Node,
        child: Option<&Node>,
    ) -> Result<(), DocumentFragmentMoveBeforeError> {
        let _ = (feature, node, child);
        match self.absent {}
    }
}

impl DocumentFragment {
    /// `DocumentFragment.querySelector`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "querySelector", throws))]
    pub fn query_selector(&self, selectors: &str) -> Result<Option<Element>, JsError> {
        let _ = selectors;
        match self.absent {}
    }

    /// `DocumentFragment.querySelectorAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "querySelectorAll", throws))]
    pub fn query_selector_all(&self, selectors: &str) -> Result<NodeList, JsError> {
        let _ = selectors;
        match self.absent {}
    }
}

/// `ShadowRoot`: [MDN](https://developer.mozilla.org/docs/Web/API/ShadowRoot).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ShadowRoot"))]
pub struct ShadowRoot {
    pub(in crate::web::sys) parent: DocumentFragment,
}

impl std::ops::Deref for ShadowRoot {
    type Target = DocumentFragment;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DocumentFragment {
        &self.parent
    }
}

impl Clone for ShadowRoot {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ShadowRoot {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ShadowRoot {}

impl Handle for ShadowRoot {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ShadowRoot {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ShadowRoot"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
