// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScriptObjectSpecifier {
    /// `Foundation.NSScriptObjectSpecifier.init(descriptor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(descriptor:)", available = "macOS 15.0")
    )]
    pub fn with_descriptor(
        platform: Platform,
        descriptor: &NsAppleEventDescriptor,
    ) -> Option<NsScriptObjectSpecifier> {
        let _ = descriptor;
        platform.never()
    }

    /// `Foundation.NSScriptObjectSpecifier.init(containerSpecifier:key:)`.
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
    ) -> NsScriptObjectSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSScriptObjectSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsScriptObjectSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSScriptObjectSpecifier.child`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "child", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn child(&self) -> Option<NsScriptObjectSpecifier> {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptObjectSpecifier.child`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "child", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_child(&self, value: Option<&NsScriptObjectSpecifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptObjectSpecifier.container`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "container", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn container(&self) -> Option<NsScriptObjectSpecifier> {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptObjectSpecifier.container`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "container",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_container(&self, value: Option<&NsScriptObjectSpecifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSScriptObjectSpecifier.containerIsObjectBeingTested`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "containerIsObjectBeingTested",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn container_is_object_being_tested(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSScriptObjectSpecifier.containerIsObjectBeingTested`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "containerIsObjectBeingTested",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_container_is_object_being_tested(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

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
}

impl NsScriptObjectSpecifier {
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
