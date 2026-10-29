// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl XmlElement {
    /// `Foundation.XMLElement.init(name:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(name:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_name(platform: Platform, name: &str) -> XmlElement {
        let _ = name;
        platform.never()
    }

    /// `Foundation.XMLElement.init(name:uri:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(name:uri:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_name_uri(platform: Platform, name: &str, uri: Option<&str>) -> XmlElement {
        let _ = (name, uri);
        platform.never()
    }

    /// `Foundation.XMLElement.init(name:stringValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(name:stringValue:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_name_string_value(
        platform: Platform,
        name: &str,
        string: Option<&str>,
    ) -> XmlElement {
        let _ = (name, string);
        platform.never()
    }

    /// `Foundation.XMLElement.init(xmlString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(xmlString:)",
            throws,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_xml_string(platform: Platform, string: &str) -> Result<XmlElement, Error> {
        let _ = string;
        platform.never()
    }

    /// `Foundation.XMLElement.elements(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "elements(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn elements_for_name(&self, name: &str) -> Vec<XmlElement> {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLElement.elements(forLocalName:uri:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "elements(forLocalName:uri:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn elements_for_local_name_uri(
        &self,
        local_name: &str,
        uri: Option<&str>,
    ) -> Vec<XmlElement> {
        let _ = (local_name, uri);
        match self.absent {}
    }

    /// `Foundation.XMLElement.addAttribute(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "addAttribute(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn add_attribute(&self, attribute: &XmlNode) {
        let _ = attribute;
        match self.absent {}
    }

    /// `Foundation.XMLElement.removeAttribute(forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "removeAttribute(forName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn remove_attribute(&self, name: &str) {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.XMLElement.attributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributes", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn attributes(&self) -> Option<Vec<XmlNode>> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLElement.attributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "attributes",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_attributes(&self, value: Option<&[&XmlNode]>) {
        let _ = value;
        match self.absent {}
    }
}
