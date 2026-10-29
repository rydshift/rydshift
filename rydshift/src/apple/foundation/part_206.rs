// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScriptClassDescription {
    /// `Foundation.NSScriptClassDescription.suiteName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "suiteName", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn suite_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.className`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "className", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn class_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.implementationClassName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "implementationClassName",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn implementation_class_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.superclass`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "superclass", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn superclass(&self) -> Option<NsScriptClassDescription> {
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.supportsCommand(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "supportsCommand(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn supports_command(&self, command_description: &NsScriptCommandDescription) -> bool {
        let _ = command_description;
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.type(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "type(forKey:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn type_(&self, key: &str) -> Option<String> {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.forKey(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "forKey(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn for_key(&self, key: &str) -> Option<NsScriptClassDescription> {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.defaultSubcontainerAttributeKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "defaultSubcontainerAttributeKey",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn default_subcontainer_attribute_key(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.isLocationRequiredToCreate(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isLocationRequiredToCreate(forKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_location_required_to_create(&self, to_many_relationship_key: &str) -> bool {
        let _ = to_many_relationship_key;
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.hasProperty(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hasProperty(forKey:)", available = "macOS 15.0")
    )]
    pub fn has_property(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }
}

impl NsScriptClassDescription {
    /// `Foundation.NSScriptClassDescription.hasOrderedToManyRelationship(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "hasOrderedToManyRelationship(forKey:)",
            available = "macOS 15.0"
        )
    )]
    pub fn has_ordered_to_many_relationship(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.hasReadableProperty(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hasReadableProperty(forKey:)", available = "macOS 15.0")
    )]
    pub fn has_readable_property(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.hasWritableProperty(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hasWritableProperty(forKey:)", available = "macOS 15.0")
    )]
    pub fn has_writable_property(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSScriptClassDescription.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsScriptClassDescription {
        platform.never()
    }
}

/// `Foundation.NSScriptCoercionHandler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptCoercionHandler",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptCoercionHandler {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptCoercionHandler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptCoercionHandler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptCoercionHandler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptCoercionHandler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptCoercionHandler) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScriptCoercionHandler {
    /// `Foundation.NSScriptCoercionHandler.shared()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "shared()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn shared(platform: Platform) -> NsScriptCoercionHandler {
        platform.never()
    }

    /// `Foundation.NSScriptCoercionHandler.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsScriptCoercionHandler {
        platform.never()
    }
}
