// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSRelativeSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSRelativeSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsRelativeSpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsRelativeSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsRelativeSpecifier {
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

    /// The value, where `object` is a `Foundation.NSRelativeSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRelativeSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRelativeSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsRelativeSpecifier {
    /// `Foundation.NSRelativeSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsRelativeSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSRelativeSpecifier.baseSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "baseSpecifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn base_specifier(&self) -> Option<NsScriptObjectSpecifier> {
        match self.absent {}
    }

    /// Sets `Foundation.NSRelativeSpecifier.baseSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "baseSpecifier",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_base_specifier(&self, value: Option<&NsScriptObjectSpecifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSRelativeSpecifier.init(descriptor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(descriptor:)", available = "macOS 15.0")
    )]
    pub fn with_descriptor(
        platform: Platform,
        descriptor: &NsAppleEventDescriptor,
    ) -> Option<NsRelativeSpecifier> {
        let _ = descriptor;
        platform.never()
    }

    /// `Foundation.NSRelativeSpecifier.init(containerSpecifier:key:)`.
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
    ) -> NsRelativeSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSRelativeSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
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
    ) -> NsRelativeSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSRelativeSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsRelativeSpecifier {
        platform.never()
    }
}

/// `Foundation.NSScriptClassDescription`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptClassDescription",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptClassDescription {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptClassDescription {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptClassDescription {
    /// The value as a `Foundation.NSClassDescription`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_class_description(&self) -> NsClassDescription {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptClassDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptClassDescription> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptClassDescription) -> bool {
        let _ = other;
        match self.absent {}
    }
}
