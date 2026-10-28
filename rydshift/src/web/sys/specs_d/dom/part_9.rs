// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.createProcessingInstruction`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createProcessingInstruction", throws)
    )]
    pub fn create_processing_instruction(
        &self,
        target: &str,
        data: &str,
    ) -> Result<ProcessingInstruction, JsError> {
        let _ = (target, data);
        match self.absent {}
    }

    /// `Document.importNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "importNode", throws))]
    pub fn import_node(&self, node: &Node) -> Result<Node, DocumentImportNodeError> {
        let _ = node;
        match self.absent {}
    }

    /// `Document.importNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "importNode", throws))]
    pub fn import_node_with_options(
        &self,
        node: &Node,
        options: BooleanOrImportNodeOptions,
    ) -> Result<Node, DocumentImportNodeError> {
        let _ = (node, options);
        match self.absent {}
    }

    /// `Document.adoptNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "adoptNode", throws))]
    pub fn adopt_node(&self, node: &Node) -> Result<Node, DocumentAdoptNodeError> {
        let _ = node;
        match self.absent {}
    }

    /// `Document.createAttribute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createAttribute", throws))]
    pub fn create_attribute(&self, local_name: &str) -> Result<Attr, InvalidCharacterError> {
        let _ = local_name;
        match self.absent {}
    }

    /// `Document.createAttributeNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createAttributeNS", throws))]
    pub fn create_attribute_ns(
        &self,
        namespace: Option<&str>,
        qualified_name: &str,
    ) -> Result<Attr, DocumentCreateAttributeNsError> {
        let _ = (namespace, qualified_name);
        match self.absent {}
    }

    /// `Document.createEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.createEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createEvent", throws))]
    pub fn create_event(&self, interface: &str) -> Result<Event, NotSupportedError> {
        let _ = interface;
        match self.absent {}
    }

    /// `Document.createRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createRange", throws))]
    pub fn create_range(&self) -> Result<Range, JsError> {
        match self.absent {}
    }

    /// `Document.createNodeIterator`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createNodeIterator"))]
    pub fn create_node_iterator(&self, root: &Node) -> NodeIterator {
        let _ = root;
        match self.absent {}
    }

    /// `Document.createNodeIterator`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createNodeIterator"))]
    pub fn create_node_iterator_with_what_to_show(
        &self,
        root: &Node,
        what_to_show: u32,
    ) -> NodeIterator {
        let _ = (root, what_to_show);
        match self.absent {}
    }
}

impl Document {
    /// `Document.createNodeIterator`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createNodeIterator"))]
    pub fn create_node_iterator_with_what_to_show_and_filter(
        &self,
        root: &Node,
        what_to_show: u32,
        filter: Option<&JsFunction>,
    ) -> NodeIterator {
        let _ = (root, what_to_show, filter);
        match self.absent {}
    }

    /// `Document.createTreeWalker`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTreeWalker"))]
    pub fn create_tree_walker(&self, root: &Node) -> TreeWalker {
        let _ = root;
        match self.absent {}
    }

    /// `Document.createTreeWalker`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTreeWalker"))]
    pub fn create_tree_walker_with_what_to_show(
        &self,
        root: &Node,
        what_to_show: u32,
    ) -> TreeWalker {
        let _ = (root, what_to_show);
        match self.absent {}
    }

    /// `Document.createTreeWalker`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTreeWalker"))]
    pub fn create_tree_walker_with_what_to_show_and_filter(
        &self,
        root: &Node,
        what_to_show: u32,
        filter: Option<&JsFunction>,
    ) -> TreeWalker {
        let _ = (root, what_to_show, filter);
        match self.absent {}
    }

    /// `Document.getElementById`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getElementById"))]
    pub fn get_element_by_id(&self, element_id: &str) -> Option<Element> {
        let _ = element_id;
        match self.absent {}
    }

    /// `Document.customElementRegistry`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Document.customElementRegistry`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "customElementRegistry"))]
    pub fn custom_element_registry(
        &self,
        feature: crate::web::sys::features::DocumentCustomElementRegistry,
    ) -> Option<CustomElementRegistry> {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.children`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "children"))]
    pub fn children(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.firstElementChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "firstElementChild"))]
    pub fn first_element_child(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Document.lastElementChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastElementChild"))]
    pub fn last_element_child(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Document.childElementCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "childElementCount"))]
    pub fn child_element_count(&self) -> u32 {
        match self.absent {}
    }
}
