// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsClassDescription {
    /// `Foundation.NSClassDescription.invalidateClassDescriptionCache()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "invalidateClassDescriptionCache()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn invalidate_class_description_cache(platform: Platform) {
        platform.never()
    }

    /// `Foundation.NSClassDescription.attributeKeys`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "attributeKeys",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn attribute_keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSClassDescription.toOneRelationshipKeys`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "toOneRelationshipKeys",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn to_one_relationship_keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSClassDescription.toManyRelationshipKeys`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "toManyRelationshipKeys",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn to_many_relationship_keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSClassDescription.inverse(forRelationshipKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "inverse(forRelationshipKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn inverse(&self, relationship_key: &str) -> Option<String> {
        let _ = relationship_key;
        match self.absent {}
    }

    /// `Foundation.NSClassDescription.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsClassDescription {
        platform.never()
    }
}

/// `Foundation.NSCloneCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSCloneCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsCloneCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsCloneCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCloneCommand {
    /// The value as a `Foundation.NSScriptCommand`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_command(&self) -> NsScriptCommand {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSCloneCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCloneCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCloneCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCloneCommand {
    /// `Foundation.NSCloneCommand.setReceiversSpecifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setReceiversSpecifier(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_receivers_specifier(&self, receivers_ref: Option<&NsScriptObjectSpecifier>) {
        let _ = receivers_ref;
        match self.absent {}
    }

    /// `Foundation.NSCloneCommand.keySpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "keySpecifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn key_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// `Foundation.NSCloneCommand.init(commandDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(commandDescription:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_command_description(
        platform: Platform,
        command_def: &NsScriptCommandDescription,
    ) -> NsCloneCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSCloneCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsCloneCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSCloneCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsCloneCommand {
        platform.never()
    }
}

/// `Foundation.NSCloseCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSCloseCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsCloseCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsCloseCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCloseCommand {
    /// The value as a `Foundation.NSScriptCommand`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_command(&self) -> NsScriptCommand {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSCloseCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCloseCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCloseCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}
