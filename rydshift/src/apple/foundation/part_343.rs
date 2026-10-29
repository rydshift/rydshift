// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl XmlDocument {
    /// `Foundation.XMLDocument.dtd`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dtd", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn dtd(&self) -> Option<Xmldtd> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDocument.dtd`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dtd", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_dtd(&self, value: Option<&Xmldtd>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLDocument.setRootElement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setRootElement(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_root_element(&self, root: &XmlElement) {
        let _ = root;
        match self.absent {}
    }

    /// `Foundation.XMLDocument.rootElement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rootElement()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn root_element(&self) -> Option<XmlElement> {
        match self.absent {}
    }

    /// `Foundation.XMLDocument.insertChild(_:at:)`.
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

    /// `Foundation.XMLDocument.insertChildren(_:at:)`.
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

    /// `Foundation.XMLDocument.removeChild(at:)`.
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

    /// `Foundation.XMLDocument.setChildren(_:)`.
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

    /// `Foundation.XMLDocument.addChild(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addChild(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn add_child(&self, child: &XmlNode) {
        let _ = child;
        match self.absent {}
    }

    /// `Foundation.XMLDocument.replaceChild(at:with:)`.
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
}

impl XmlDocument {
    /// `Foundation.XMLDocument.xmlData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "xmlData", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn xml_data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.XMLDocument.validate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "validate()",
            throws,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn validate(&self) -> Result<(), Error> {
        match self.absent {}
    }
}

/// `Foundation.XMLElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.XMLElement",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct XmlElement {
    pub(crate) absent: Absent,
}

impl Clone for XmlElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl XmlElement {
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

    /// The value, where `object` is a `Foundation.XMLElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<XmlElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &XmlElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}
