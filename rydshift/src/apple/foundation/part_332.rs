// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Xmldtd {
    /// `Foundation.XMLDTD.replaceChild(at:with:)`.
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

    /// `Foundation.XMLDTD.entityDeclaration(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "entityDeclaration(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn entity_declaration(&self, name: &str) -> Option<XmldtdNode> {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLDTD.notationDeclaration(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "notationDeclaration(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn notation_declaration(&self, name: &str) -> Option<XmldtdNode> {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLDTD.elementDeclaration(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "elementDeclaration(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn element_declaration(&self, name: &str) -> Option<XmldtdNode> {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLDTD.attributeDeclaration(forName:elementName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "attributeDeclaration(forName:elementName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn attribute_declaration(&self, name: &str, element_name: &str) -> Option<XmldtdNode> {
        let _ = (name, element_name);
        match self.absent {}
    }

    /// `Foundation.XMLDTD.predefinedEntityDeclaration(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "predefinedEntityDeclaration(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn predefined_entity_declaration(platform: Platform, name: &str) -> Option<XmldtdNode> {
        let _ = name;
        platform.never()
    }
}

/// `Foundation.XMLDTDNode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.XMLDTDNode",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct XmldtdNode {
    pub(crate) absent: Absent,
}

impl Clone for XmldtdNode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl XmldtdNode {
    /// The value as a `Foundation.XMLNode`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_xml_node(&self) -> XmlNode {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.XMLDTDNode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<XmldtdNode> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &XmldtdNode) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl XmldtdNode {
    /// `Foundation.XMLDTDNode.init(xmlString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(xmlString:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_xml_string(platform: Platform, string: &str) -> Option<XmldtdNode> {
        let _ = string;
        platform.never()
    }

    /// `Foundation.XMLDTDNode.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> XmldtdNode {
        platform.never()
    }

    /// `Foundation.XMLDTDNode.isExternal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isExternal", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn is_external(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.XMLDTDNode.publicID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "publicID", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn public_id(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDTDNode.publicID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "publicID",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_public_id(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLDTDNode.systemID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "systemID", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn system_id(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDTDNode.systemID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "systemID",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_system_id(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLDTDNode.notationName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "notationName",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn notation_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDTDNode.notationName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "notationName",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_notation_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
