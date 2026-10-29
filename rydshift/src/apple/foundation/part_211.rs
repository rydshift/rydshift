// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScriptObjectSpecifier {
    /// `Foundation.NSScriptObjectSpecifier.containerIsRangeContainerObject`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "containerIsRangeContainerObject",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn container_is_range_container_object(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptObjectSpecifier.containerIsRangeContainerObject`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "containerIsRangeContainerObject",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_container_is_range_container_object(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptObjectSpecifier.key`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "key", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn key(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptObjectSpecifier.key`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "key", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_key(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptObjectSpecifier.containerClassDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "containerClassDescription",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn container_class_description(&self) -> Option<NsScriptClassDescription> {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptObjectSpecifier.containerClassDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "containerClassDescription",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_container_class_description(&self, value: Option<&NsScriptClassDescription>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptObjectSpecifier.keyClassDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "keyClassDescription",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn key_class_description(&self) -> Option<NsScriptClassDescription> {
        match self.absent {}
    }

    /// `Foundation.NSScriptObjectSpecifier.evaluationErrorNumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "evaluationErrorNumber",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn evaluation_error_number(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptObjectSpecifier.evaluationErrorNumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "evaluationErrorNumber",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_evaluation_error_number(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptObjectSpecifier.evaluationError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "evaluationError",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn evaluation_error(&self) -> Option<NsScriptObjectSpecifier> {
        match self.absent {}
    }
}

impl NsScriptObjectSpecifier {
    /// `Foundation.NSScriptObjectSpecifier.descriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "descriptor", available = "macOS 15.0")
    )]
    pub fn descriptor(&self) -> Option<NsAppleEventDescriptor> {
        match self.absent {}
    }

    /// `Foundation.NSScriptObjectSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsScriptObjectSpecifier {
        platform.never()
    }

    /// `Foundation.NSScriptObjectSpecifier.encode(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(with:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `Foundation.NSScriptSuiteRegistry`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptSuiteRegistry",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptSuiteRegistry {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptSuiteRegistry {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptSuiteRegistry {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptSuiteRegistry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptSuiteRegistry> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptSuiteRegistry) -> bool {
        let _ = other;
        match self.absent {}
    }
}
