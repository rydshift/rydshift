// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMiddleSpecifier {
    /// `Foundation.NSMiddleSpecifier.init(descriptor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(descriptor:)", available = "macOS 15.0")
    )]
    pub fn with_descriptor(
        platform: Platform,
        descriptor: &NsAppleEventDescriptor,
    ) -> Option<NsMiddleSpecifier> {
        let _ = descriptor;
        platform.never()
    }

    /// `Foundation.NSMiddleSpecifier.init(containerSpecifier:key:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerSpecifier:key:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_specifier_key(
        platform: Platform,
        container: &NsScriptObjectSpecifier,
        property: &str,
    ) -> NsMiddleSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSMiddleSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
    ) -> NsMiddleSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSMiddleSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsMiddleSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSMiddleSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsMiddleSpecifier {
        platform.never()
    }
}

/// `Foundation.NSMoveCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSMoveCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsMoveCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsMoveCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMoveCommand {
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

    /// The value, where `object` is a `Foundation.NSMoveCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMoveCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMoveCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMoveCommand {
    /// `Foundation.NSMoveCommand.setReceiversSpecifier(_:)`.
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

    /// `Foundation.NSMoveCommand.keySpecifier`.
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

    /// `Foundation.NSMoveCommand.init(commandDescription:)`.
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
    ) -> NsMoveCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSMoveCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsMoveCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSMoveCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsMoveCommand {
        platform.never()
    }
}

/// `Foundation.NSMutableArray`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableArray"))]
pub struct NsMutableArray {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableArray {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableArray {
    /// The value as a `Foundation.NSArray`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_array(&self) -> NsArray {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableArray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableArray> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableArray) -> bool {
        let _ = other;
        match self.absent {}
    }
}
