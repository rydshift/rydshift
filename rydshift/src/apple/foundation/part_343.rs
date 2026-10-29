// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ValueTransformer {
    /// `Foundation.ValueTransformer.setValueTransformer(_:forName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setValueTransformer(_:forName:)")
    )]
    pub fn set_value_transformer(
        platform: Platform,
        transformer: Option<&ValueTransformer>,
        name: &NsValueTransformerName,
    ) {
        let _ = (transformer, name);
        platform.never()
    }

    /// `Foundation.ValueTransformer.init(forName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forName:)"))]
    pub fn with_for_name(
        platform: Platform,
        name: &NsValueTransformerName,
    ) -> Option<ValueTransformer> {
        let _ = name;
        platform.never()
    }

    /// `Foundation.ValueTransformer.valueTransformerNames()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "valueTransformerNames()")
    )]
    pub fn value_transformer_names(platform: Platform) -> Vec<NsValueTransformerName> {
        platform.never()
    }

    /// `Foundation.ValueTransformer.allowsReverseTransformation()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "allowsReverseTransformation()")
    )]
    pub fn allows_reverse_transformation(platform: Platform) -> bool {
        platform.never()
    }

    /// `Foundation.ValueTransformer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ValueTransformer {
        platform.never()
    }
}

/// `Foundation.XMLDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.XMLDocument",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct XmlDocument {
    pub(crate) absent: Absent,
}

impl Clone for XmlDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl XmlDocument {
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

    /// The value, where `object` is a `Foundation.XMLDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<XmlDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &XmlDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
