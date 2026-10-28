// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl XmlElement {
    /// `Foundation.XMLElement.attribute(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "attribute(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn attribute_for_name(&self, name: &str) -> Option<XmlNode> {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLElement.attribute(forLocalName:uri:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "attribute(forLocalName:uri:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn attribute_for_local_name_uri(
        &self,
        local_name: &str,
        uri: Option<&str>,
    ) -> Option<XmlNode> {
        let _ = (local_name, uri);
        match self.absent {}
    }

    /// `Foundation.XMLElement.addNamespace(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "addNamespace(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn add_namespace(&self, a_namespace: &XmlNode) {
        let _ = a_namespace;
        match self.absent {}
    }

    /// `Foundation.XMLElement.removeNamespace(forPrefix:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "removeNamespace(forPrefix:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn remove_namespace(&self, name: &str) {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLElement.namespaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "namespaces", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn namespaces(&self) -> Option<Vec<XmlNode>> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLElement.namespaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "namespaces",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_namespaces(&self, value: Option<&[&XmlNode]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLElement.namespace(forPrefix:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "namespace(forPrefix:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn namespace(&self, name: &str) -> Option<XmlNode> {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLElement.resolveNamespace(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "resolveNamespace(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn resolve_namespace(&self, name: &str) -> Option<XmlNode> {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLElement.resolvePrefix(forNamespaceURI:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "resolvePrefix(forNamespaceURI:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn resolve_prefix(&self, namespace_uri: &str) -> Option<String> {
        let _ = namespace_uri;
        match self.absent {}
    }

    /// `Foundation.XMLElement.insertChild(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "insertChild(_:at:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn insert_child(&self, child: &XmlNode, index: isize) {
        let _ = (child, index);
        match self.absent {}
    }
}

impl XmlElement {
    /// `Foundation.XMLElement.insertChildren(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "insertChildren(_:at:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn insert_children(&self, children: &[&XmlNode], index: isize) {
        let _ = (children, index);
        match self.absent {}
    }

    /// `Foundation.XMLElement.removeChild(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "removeChild(at:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn remove_child(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.XMLElement.setChildren(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setChildren(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_children(&self, children: Option<&[&XmlNode]>) {
        let _ = children;
        match self.absent {}
    }

    /// `Foundation.XMLElement.addChild(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addChild(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn add_child(&self, child: &XmlNode) {
        let _ = child;
        match self.absent {}
    }

    /// `Foundation.XMLElement.replaceChild(at:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "replaceChild(at:with:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn replace_child(&self, index: isize, node: &XmlNode) {
        let _ = (index, node);
        match self.absent {}
    }

    /// `Foundation.XMLElement.normalizeAdjacentTextNodesPreservingCDATA(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "normalizeAdjacentTextNodesPreservingCDATA(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn normalize_adjacent_text_nodes_preserving_cdata(&self, preserve: bool) {
        let _ = preserve;
        match self.absent {}
    }

    /// `Foundation.XMLElement.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> XmlElement {
        platform.never()
    }
}
