// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.XMLNode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.XMLNode",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct XmlNode {
    pub(crate) absent: Absent,
}

impl Clone for XmlNode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl XmlNode {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.XMLNode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<XmlNode> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &XmlNode) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl XmlNode {
    /// `Foundation.XMLNode.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> XmlNode {
        platform.never()
    }

    /// `Foundation.XMLNode.name`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "name", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLNode.name`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "name", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLNode.stringValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "stringValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn string_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLNode.stringValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "stringValue",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_string_value(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLNode.setStringValue(_:resolvingEntities:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setStringValue(_:resolvingEntities:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_string_value_resolving_entities(&self, string: &str, resolve: bool) {
        let _ = (string, resolve);
        match self.absent {}
    }

    /// `Foundation.XMLNode.index`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "index", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn index_(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.XMLNode.level`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "level", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn level(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.XMLNode.rootDocument`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "rootDocument",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn root_document(&self) -> Option<XmlDocument> {
        match self.absent {}
    }

    /// `Foundation.XMLNode.parent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "parent", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn parent(&self) -> Option<XmlNode> {
        match self.absent {}
    }
}
