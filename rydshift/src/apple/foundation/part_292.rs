// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl XmlDocument {
    /// `Foundation.XMLDocument.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> XmlDocument {
        platform.never()
    }

    /// `Foundation.XMLDocument.init(rootElement:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(rootElement:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_root_element(platform: Platform, element: Option<&XmlElement>) -> XmlDocument {
        let _ = element;
        platform.never()
    }

    /// `Foundation.XMLDocument.characterEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "characterEncoding",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn character_encoding(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDocument.characterEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "characterEncoding",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_character_encoding(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLDocument.version`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "version", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn version(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDocument.version`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "version",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_version(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLDocument.isStandalone`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isStandalone",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_standalone(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDocument.isStandalone`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isStandalone",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_is_standalone(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLDocument.mimeType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "mimeType", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn mime_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLDocument.mimeType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "mimeType",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_mime_type(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
