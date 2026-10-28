// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Node {
    /// `Node.nodeType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nodeType"))]
    pub fn node_type(&self) -> u16 {
        match self.absent {}
    }

    /// `Node.nodeName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nodeName"))]
    pub fn node_name(&self) -> String {
        match self.absent {}
    }

    /// `Node.baseURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseURI", throws))]
    pub fn base_uri(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Node.isConnected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isConnected"))]
    pub fn is_connected(&self) -> bool {
        match self.absent {}
    }

    /// `Node.ownerDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ownerDocument"))]
    pub fn owner_document(&self) -> Option<Document> {
        match self.absent {}
    }

    /// `Node.getRootNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRootNode"))]
    pub fn get_root_node(&self) -> Node {
        match self.absent {}
    }

    /// `Node.getRootNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRootNode"))]
    pub fn get_root_node_with_options(&self, options: &GetRootNodeOptions) -> Node {
        let _ = options;
        match self.absent {}
    }

    /// `Node.parentNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "parentNode"))]
    pub fn parent_node(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.parentElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "parentElement"))]
    pub fn parent_element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Node.hasChildNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hasChildNodes"))]
    pub fn has_child_nodes(&self) -> bool {
        match self.absent {}
    }
}

impl Node {
    /// `Node.childNodes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "childNodes"))]
    pub fn child_nodes(&self) -> NodeList {
        match self.absent {}
    }

    /// `Node.firstChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "firstChild"))]
    pub fn first_child(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.lastChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastChild"))]
    pub fn last_child(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.previousSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "previousSibling"))]
    pub fn previous_sibling(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.nextSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nextSibling"))]
    pub fn next_sibling(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `Node.nodeValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nodeValue"))]
    pub fn node_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Node.nodeValue`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "nodeValue", throws))]
    pub fn set_node_value(&self, value: Option<&str>) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Node.textContent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textContent"))]
    pub fn text_content(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Node.textContent`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "textContent"))]
    pub fn set_text_content(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Node.normalize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "normalize", throws))]
    pub fn normalize(&self) -> Result<(), IndexSizeError> {
        match self.absent {}
    }
}
