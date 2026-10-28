// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsValue {
    /// `Foundation.NSValue.sizeValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sizeValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn size_value(&self) -> CgSize {
        match self.absent {}
    }

    /// `Foundation.NSValue.rectValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rectValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn rect_value(&self) -> CgRect {
        match self.absent {}
    }

    /// `Foundation.NSValue.edgeInsetsValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "edgeInsetsValue",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn edge_insets_value(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// `Foundation.NSValue.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsValue {
        platform.never()
    }

    /// `Foundation.NSValue.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSValue.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSValueTransformerName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSValueTransformerName")
)]
pub struct NsValueTransformerName {
    pub(crate) absent: Absent,
}

impl Clone for NsValueTransformerName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsValueTransformerName {
    /// `Foundation.NSValueTransformerName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsValueTransformerName {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsValueTransformerName {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.negateBooleanTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "negateBooleanTransformerName")
    )]
    pub fn negate_boolean_transformer_name(platform: Platform) -> NsValueTransformerName {
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.isNilTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isNilTransformerName")
    )]
    pub fn is_nil_transformer_name(platform: Platform) -> NsValueTransformerName {
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.isNotNilTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isNotNilTransformerName")
    )]
    pub fn is_not_nil_transformer_name(platform: Platform) -> NsValueTransformerName {
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.secureUnarchiveFromDataTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secureUnarchiveFromDataTransformerName")
    )]
    pub fn secure_unarchive_from_data_transformer_name(
        platform: Platform,
    ) -> NsValueTransformerName {
        platform.never()
    }
}

/// `Foundation.NSWhoseSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSWhoseSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsWhoseSpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsWhoseSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWhoseSpecifier {
    /// The value as a `Foundation.NSScriptObjectSpecifier`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSWhoseSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWhoseSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWhoseSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}
