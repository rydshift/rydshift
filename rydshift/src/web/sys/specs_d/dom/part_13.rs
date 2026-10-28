// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ShadowRoot {
    /// `ShadowRoot.mode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mode"))]
    pub fn mode(&self) -> ShadowRootMode {
        match self.absent {}
    }

    /// `ShadowRoot.delegatesFocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "delegatesFocus"))]
    pub fn delegates_focus(&self) -> bool {
        match self.absent {}
    }

    /// `ShadowRoot.serializable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.serializable`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serializable"))]
    pub fn serializable(&self, feature: crate::web::sys::features::ShadowRootSerializable) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `ShadowRoot.slotAssignment`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "slotAssignment"))]
    pub fn slot_assignment(&self) -> SlotAssignmentMode {
        match self.absent {}
    }

    /// `ShadowRoot.clonable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.clonable`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clonable"))]
    pub fn clonable(&self, feature: crate::web::sys::features::ShadowRootClonable) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `ShadowRoot.host`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "host"))]
    pub fn host(&self) -> Element {
        match self.absent {}
    }

    /// `ShadowRoot.customElementRegistry`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.customElementRegistry`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "customElementRegistry"))]
    pub fn custom_element_registry(
        &self,
        feature: crate::web::sys::features::ShadowRootCustomElementRegistry,
    ) -> Option<CustomElementRegistry> {
        let _ = feature;
        match self.absent {}
    }
}

/// `Element`: [MDN](https://developer.mozilla.org/docs/Web/API/Element).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Element"))]
pub struct Element {
    pub(in crate::web::sys) parent: Node,
}

impl std::ops::Deref for Element {
    type Target = Node;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Node {
        &self.parent
    }
}

impl Clone for Element {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Element {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Element {}

impl Handle for Element {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Element {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Element"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Element {
    /// `Element.namespaceURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "namespaceURI"))]
    pub fn namespace_uri(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.prefix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "prefix"))]
    pub fn prefix(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.localName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "localName"))]
    pub fn local_name(&self) -> String {
        match self.absent {}
    }

    /// `Element.tagName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tagName"))]
    pub fn tag_name(&self) -> String {
        match self.absent {}
    }

    /// `Element.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `Element.id`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "id"))]
    pub fn set_id(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.className`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "className"))]
    pub fn class_name(&self) -> String {
        match self.absent {}
    }

    /// `Element.className`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "className"))]
    pub fn set_class_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.classList`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "classList"))]
    pub fn class_list(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `Element.slot`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "slot"))]
    pub fn slot(&self) -> String {
        match self.absent {}
    }
}
