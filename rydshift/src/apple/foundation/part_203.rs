// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScriptCommandDescription {
    /// `Foundation.NSScriptCommandDescription.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(
        platform: Platform,
        in_coder: &NsCoder,
    ) -> Option<NsScriptCommandDescription> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSScriptCommandDescription.suiteName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "suiteName", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn suite_name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommandDescription.commandName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "commandName", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn command_name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommandDescription.commandClassName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "commandClassName",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn command_class_name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommandDescription.returnType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "returnType", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn return_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommandDescription.argumentNames`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "argumentNames",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn argument_names(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommandDescription.typeForArgument(withName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "typeForArgument(withName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn type_for_argument(&self, argument_name: &str) -> Option<String> {
        let _ = argument_name;
        match self.absent {}
    }

    /// `Foundation.NSScriptCommandDescription.isOptionalArgument(withName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isOptionalArgument(withName:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_optional_argument(&self, argument_name: &str) -> bool {
        let _ = argument_name;
        match self.absent {}
    }

    /// `Foundation.NSScriptCommandDescription.createCommandInstance()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "createCommandInstance()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn create_command_instance(&self) -> NsScriptCommand {
        match self.absent {}
    }

    /// `Foundation.NSScriptCommandDescription.encode(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(with:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `Foundation.NSScriptExecutionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptExecutionContext",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptExecutionContext {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptExecutionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptExecutionContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptExecutionContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptExecutionContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptExecutionContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScriptExecutionContext {
    /// `Foundation.NSScriptExecutionContext.shared()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "shared()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn shared(platform: Platform) -> NsScriptExecutionContext {
        platform.never()
    }

    /// `Foundation.NSScriptExecutionContext.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsScriptExecutionContext {
        platform.never()
    }
}

/// `Foundation.NSScriptObjectSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptObjectSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptObjectSpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptObjectSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptObjectSpecifier {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptObjectSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptObjectSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptObjectSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}
