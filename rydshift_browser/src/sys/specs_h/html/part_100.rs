// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTemplateElement {
    /// `HTMLTemplateElement.shadowRootSlotAssignment`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSlotAssignment`).
    #[cfg_attr(rydshift, rydshift::host(setter = "shadowRootSlotAssignment"))]
    pub fn set_shadow_root_slot_assignment(
        &self,
        feature: crate::features::HtmlTemplateElementShadowRootSlotAssignment,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootClonable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootClonable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shadowRootClonable"))]
    pub fn shadow_root_clonable(
        &self,
        feature: crate::features::HtmlTemplateElementShadowRootClonable,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootClonable`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootClonable`).
    #[cfg_attr(rydshift, rydshift::host(setter = "shadowRootClonable"))]
    pub fn set_shadow_root_clonable(
        &self,
        feature: crate::features::HtmlTemplateElementShadowRootClonable,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootCustomElementRegistry`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootCustomElementRegistry`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shadowRootCustomElementRegistry"))]
    pub fn shadow_root_custom_element_registry(
        &self,
        feature: crate::features::HtmlTemplateElementShadowRootCustomElementRegistry,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootCustomElementRegistry`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootCustomElementRegistry`).
    #[cfg_attr(rydshift, rydshift::host(setter = "shadowRootCustomElementRegistry"))]
    pub fn set_shadow_root_custom_element_registry(
        &self,
        feature: crate::features::HtmlTemplateElementShadowRootCustomElementRegistry,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `HTMLSlotElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLSlotElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLSlotElement"))]
pub struct HtmlSlotElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlSlotElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlSlotElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlSlotElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlSlotElement {}

impl Handle for HtmlSlotElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlSlotElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLSlotElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlSlotElement {
    /// `HTMLSlotElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLSlotElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSlotElement.assignedNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "assignedNodes"))]
    pub fn assigned_nodes(&self) -> Vec<Node> {
        match self.absent {}
    }

    /// `HTMLSlotElement.assignedNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "assignedNodes"))]
    pub fn assigned_nodes_with_options(&self, options: &AssignedNodesOptions) -> Vec<Node> {
        let _ = options;
        match self.absent {}
    }

    /// `HTMLSlotElement.assignedElements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "assignedElements"))]
    pub fn assigned_elements(&self) -> Vec<Element> {
        match self.absent {}
    }

    /// `HTMLSlotElement.assignedElements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "assignedElements"))]
    pub fn assigned_elements_with_options(&self, options: &AssignedNodesOptions) -> Vec<Element> {
        let _ = options;
        match self.absent {}
    }

    /// `HTMLSlotElement.assign`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "assign", variadic))]
    pub fn assign(&self, nodes: &[ElementOrText]) {
        let _ = nodes;
        match self.absent {}
    }
}
