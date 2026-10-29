// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl XmlNode {
    /// `Foundation.XMLNode.childCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "childCount", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn child_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.XMLNode.children`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "children", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn children(&self) -> Option<Vec<XmlNode>> {
        match self.absent {}
    }

    /// `Foundation.XMLNode.child(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "child(at:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn child(&self, index: isize) -> Option<XmlNode> {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.XMLNode.previousSibling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "previousSibling",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn previous_sibling(&self) -> Option<XmlNode> {
        match self.absent {}
    }

    /// `Foundation.XMLNode.nextSibling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "nextSibling", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn next_sibling(&self) -> Option<XmlNode> {
        match self.absent {}
    }

    /// `Foundation.XMLNode.previous`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "previous", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn previous(&self) -> Option<XmlNode> {
        match self.absent {}
    }

    /// `Foundation.XMLNode.next`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "next", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn next_(&self) -> Option<XmlNode> {
        match self.absent {}
    }

    /// `Foundation.XMLNode.detach()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "detach()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn detach(&self) {
        match self.absent {}
    }

    /// `Foundation.XMLNode.xPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "xPath", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn x_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.XMLNode.localName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localName", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn local_name(&self) -> Option<String> {
        match self.absent {}
    }
}

impl XmlNode {
    /// `Foundation.XMLNode.prefix`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefix", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn prefix(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.XMLNode.uri`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "uri", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn uri(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLNode.uri`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "uri", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_uri(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLNode.localName(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "localName(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn local_name_for_name(platform: Platform, name: &str) -> String {
        let _ = name;
        platform.never()
    }

    /// `Foundation.XMLNode.prefix(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "prefix(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn prefix_for_name(platform: Platform, name: &str) -> Option<String> {
        let _ = name;
        platform.never()
    }

    /// `Foundation.XMLNode.predefinedNamespace(forPrefix:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "predefinedNamespace(forPrefix:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn predefined_namespace(platform: Platform, name: &str) -> Option<XmlNode> {
        let _ = name;
        platform.never()
    }

    /// `Foundation.XMLNode.description`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "description", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.XMLNode.xmlString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "xmlString", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn xml_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.XMLNode.canonicalXMLStringPreservingComments(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "canonicalXMLStringPreservingComments(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn canonical_xml_string_preserving_comments(&self, comments: bool) -> String {
        let _ = comments;
        match self.absent {}
    }

    /// `Foundation.XMLNode.nodes(forXPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "nodes(forXPath:)",
            throws,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn nodes(&self, xpath: &str) -> Result<Vec<XmlNode>, Error> {
        let _ = xpath;
        match self.absent {}
    }
}
