// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.NSScriptObjectSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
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
    ) -> NsScriptObjectSpecifier {
        let _ = (class_desc, container, property);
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
}
