// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.XMLParser.ExternalEntityResolvingPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.XMLParser.ExternalEntityResolvingPolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XmlParserExternalEntityResolvingPolicy(pub usize);

impl XmlParserExternalEntityResolvingPolicy {
    /// `Foundation.XMLParser.ExternalEntityResolvingPolicy.never`.
    pub const NEVER: XmlParserExternalEntityResolvingPolicy =
        XmlParserExternalEntityResolvingPolicy(0);

    /// `Foundation.XMLParser.ExternalEntityResolvingPolicy.noNetwork`.
    pub const NO_NETWORK: XmlParserExternalEntityResolvingPolicy =
        XmlParserExternalEntityResolvingPolicy(1);

    /// `Foundation.XMLParser.ExternalEntityResolvingPolicy.sameOriginOnly`.
    pub const SAME_ORIGIN_ONLY: XmlParserExternalEntityResolvingPolicy =
        XmlParserExternalEntityResolvingPolicy(2);

    /// `Foundation.XMLParser.ExternalEntityResolvingPolicy.always`.
    pub const ALWAYS: XmlParserExternalEntityResolvingPolicy =
        XmlParserExternalEntityResolvingPolicy(3);
}

/// `Foundation.XMLDTD`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.XMLDTD",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct Xmldtd {
    pub(crate) absent: Absent,
}

impl Clone for Xmldtd {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Xmldtd {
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

    /// The value, where `object` is a `Foundation.XMLDTD`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Xmldtd> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Xmldtd) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Xmldtd {
    /// `Foundation.XMLDTD.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> Xmldtd {
        platform.never()
    }

    /// `Foundation.XMLDTD.publicID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "publicID", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn public_id(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDTD.publicID`.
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

    /// `Foundation.XMLDTD.systemID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "systemID", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn system_id(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDTD.systemID`.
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

    /// `Foundation.XMLDTD.insertChild(_:at:)`.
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

    /// `Foundation.XMLDTD.insertChildren(_:at:)`.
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

    /// `Foundation.XMLDTD.removeChild(at:)`.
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

    /// `Foundation.XMLDTD.setChildren(_:)`.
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

    /// `Foundation.XMLDTD.addChild(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addChild(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn add_child(&self, child: &XmlNode) {
        let _ = child;
        match self.absent {}
    }
}
