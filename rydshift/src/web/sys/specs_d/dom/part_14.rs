// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.slot`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "slot"))]
    pub fn set_slot(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.hasAttributes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hasAttributes"))]
    pub fn has_attributes(&self) -> bool {
        match self.absent {}
    }

    /// `Element.attributes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "attributes"))]
    pub fn attributes(&self) -> NamedNodeMap {
        match self.absent {}
    }

    /// `Element.getAttributeNames`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttributeNames"))]
    pub fn get_attribute_names(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Element.getAttribute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttribute"))]
    pub fn get_attribute(&self, qualified_name: &str) -> Option<String> {
        let _ = qualified_name;
        match self.absent {}
    }

    /// `Element.getAttributeNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttributeNS"))]
    pub fn get_attribute_ns(&self, namespace: Option<&str>, local_name: &str) -> Option<String> {
        let _ = (namespace, local_name);
        match self.absent {}
    }

    /// `Element.setAttribute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setAttribute", throws))]
    pub fn set_attribute(
        &self,
        qualified_name: &str,
        value: TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString,
    ) -> Result<(), JsError> {
        let _ = (qualified_name, value);
        match self.absent {}
    }

    /// `Element.setAttributeNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setAttributeNS", throws))]
    pub fn set_attribute_ns(
        &self,
        namespace: Option<&str>,
        qualified_name: &str,
        value: TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString,
    ) -> Result<(), JsError> {
        let _ = (namespace, qualified_name, value);
        match self.absent {}
    }

    /// `Element.removeAttribute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeAttribute", throws))]
    pub fn remove_attribute(&self, qualified_name: &str) -> Result<(), JsError> {
        let _ = qualified_name;
        match self.absent {}
    }

    /// `Element.removeAttributeNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeAttributeNS", throws))]
    pub fn remove_attribute_ns(
        &self,
        namespace: Option<&str>,
        local_name: &str,
    ) -> Result<(), JsError> {
        let _ = (namespace, local_name);
        match self.absent {}
    }
}

impl Element {
    /// `Element.toggleAttribute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toggleAttribute", throws))]
    pub fn toggle_attribute(&self, qualified_name: &str) -> Result<bool, InvalidCharacterError> {
        let _ = qualified_name;
        match self.absent {}
    }

    /// `Element.toggleAttribute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toggleAttribute", throws))]
    pub fn toggle_attribute_with_force(
        &self,
        qualified_name: &str,
        force: bool,
    ) -> Result<bool, InvalidCharacterError> {
        let _ = (qualified_name, force);
        match self.absent {}
    }

    /// `Element.hasAttribute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hasAttribute"))]
    pub fn has_attribute(&self, qualified_name: &str) -> bool {
        let _ = qualified_name;
        match self.absent {}
    }

    /// `Element.hasAttributeNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hasAttributeNS"))]
    pub fn has_attribute_ns(&self, namespace: Option<&str>, local_name: &str) -> bool {
        let _ = (namespace, local_name);
        match self.absent {}
    }

    /// `Element.getAttributeNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttributeNode"))]
    pub fn get_attribute_node(&self, qualified_name: &str) -> Option<Attr> {
        let _ = qualified_name;
        match self.absent {}
    }

    /// `Element.getAttributeNodeNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttributeNodeNS"))]
    pub fn get_attribute_node_ns(&self, namespace: Option<&str>, local_name: &str) -> Option<Attr> {
        let _ = (namespace, local_name);
        match self.absent {}
    }

    /// `Element.setAttributeNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setAttributeNode", throws))]
    pub fn set_attribute_node(&self, attr: &Attr) -> Result<Option<Attr>, JsError> {
        let _ = attr;
        match self.absent {}
    }

    /// `Element.setAttributeNodeNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setAttributeNodeNS", throws))]
    pub fn set_attribute_node_ns(&self, attr: &Attr) -> Result<Option<Attr>, JsError> {
        let _ = attr;
        match self.absent {}
    }

    /// `Element.removeAttributeNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeAttributeNode", throws))]
    pub fn remove_attribute_node(&self, attr: &Attr) -> Result<Attr, NotFoundError> {
        let _ = attr;
        match self.absent {}
    }

    /// `Element.attachShadow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "attachShadow", throws))]
    pub fn attach_shadow(&self, init: &ShadowRootInit) -> Result<ShadowRoot, NotSupportedError> {
        let _ = init;
        match self.absent {}
    }
}
