// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSScriptCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptCommand {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScriptCommand {
    /// `Foundation.NSScriptCommand.init(commandDescription:)`.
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
    ) -> NsScriptCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSScriptCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsScriptCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSScriptCommand.commandDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "commandDescription",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn command_description(&self) -> NsScriptCommandDescription {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.receiversSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "receiversSpecifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn receivers_specifier(&self) -> Option<NsScriptObjectSpecifier> {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptCommand.receiversSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "receiversSpecifier",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_receivers_specifier(&self, value: Option<&NsScriptObjectSpecifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.isWellFormed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isWellFormed",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_well_formed(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.scriptErrorNumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "scriptErrorNumber",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn script_error_number(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptCommand.scriptErrorNumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "scriptErrorNumber",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_script_error_number(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.scriptErrorOffendingObjectDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "scriptErrorOffendingObjectDescriptor",
            available = "macOS 15.0"
        )
    )]
    pub fn script_error_offending_object_descriptor(&self) -> Option<NsAppleEventDescriptor> {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptCommand.scriptErrorOffendingObjectDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "scriptErrorOffendingObjectDescriptor",
            set,
            available = "macOS 15.0"
        )
    )]
    pub fn set_script_error_offending_object_descriptor(
        &self,
        value: Option<&NsAppleEventDescriptor>,
    ) {
        let _ = value;
        match self.absent {}
    }
}
