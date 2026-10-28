// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScriptCommand {
    /// `Foundation.NSScriptCommand.scriptErrorExpectedTypeDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "scriptErrorExpectedTypeDescriptor",
            available = "macOS 15.0"
        )
    )]
    pub fn script_error_expected_type_descriptor(&self) -> Option<NsAppleEventDescriptor> {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptCommand.scriptErrorExpectedTypeDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "scriptErrorExpectedTypeDescriptor",
            set,
            available = "macOS 15.0"
        )
    )]
    pub fn set_script_error_expected_type_descriptor(
        &self,
        value: Option<&NsAppleEventDescriptor>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.scriptErrorString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "scriptErrorString",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn script_error_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptCommand.scriptErrorString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "scriptErrorString",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_script_error_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.current()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "current()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn current(platform: Platform) -> Option<NsScriptCommand> {
        platform.never()
    }

    /// `Foundation.NSScriptCommand.appleEvent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "appleEvent", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn apple_event(&self) -> Option<NsAppleEventDescriptor> {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.suspendExecution()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "suspendExecution()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn suspend_execution(&self) {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.resumeExecution(withResult:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "resumeExecution(withResult:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn resume_execution(&self, result: Option<&NsObject>) {
        let _ = result;
        match self.absent {}
    }

    /// `Foundation.NSScriptCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsScriptCommand {
        platform.never()
    }

    /// `Foundation.NSScriptCommand.encode(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(with:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `Foundation.NSScriptCommandDescription`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptCommandDescription",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptCommandDescription {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptCommandDescription {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptCommandDescription {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptCommandDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptCommandDescription> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptCommandDescription) -> bool {
        let _ = other;
        match self.absent {}
    }
}
