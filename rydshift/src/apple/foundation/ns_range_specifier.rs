// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSRangeSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSRangeSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsRangeSpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsRangeSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsRangeSpecifier {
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

    /// The value, where `object` is a `Foundation.NSRangeSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRangeSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRangeSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsRangeSpecifier {
    /// `Foundation.NSRangeSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsRangeSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSRangeSpecifier.init(containerClassDescription:containerSpecifier:key:start:end:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:start:end:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key_start_end(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
        start_spec: Option<&NsScriptObjectSpecifier>,
        end_spec: Option<&NsScriptObjectSpecifier>,
    ) -> NsRangeSpecifier {
        let _ = (class_desc, container, property, start_spec, end_spec);
        platform.never()
    }

    /// `Foundation.NSRangeSpecifier.startSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "startSpecifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn start_specifier(&self) -> Option<NsScriptObjectSpecifier> {
        match self.absent {}
    }

    /// Sets `Foundation.NSRangeSpecifier.startSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "startSpecifier",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_start_specifier(&self, value: Option<&NsScriptObjectSpecifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSRangeSpecifier.endSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "endSpecifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn end_specifier(&self) -> Option<NsScriptObjectSpecifier> {
        match self.absent {}
    }

    /// Sets `Foundation.NSRangeSpecifier.endSpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "endSpecifier",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_end_specifier(&self, value: Option<&NsScriptObjectSpecifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSRangeSpecifier.init(descriptor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(descriptor:)", available = "macOS 15.0")
    )]
    pub fn with_descriptor(
        platform: Platform,
        descriptor: &NsAppleEventDescriptor,
    ) -> Option<NsRangeSpecifier> {
        let _ = descriptor;
        platform.never()
    }

    /// `Foundation.NSRangeSpecifier.init(containerSpecifier:key:)`.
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
    ) -> NsRangeSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSRangeSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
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
    ) -> NsRangeSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSRangeSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsRangeSpecifier {
        platform.never()
    }
}

/// `Foundation.NSRecursiveLock`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSRecursiveLock"))]
pub struct NsRecursiveLock {
    pub(crate) absent: Absent,
}

impl Clone for NsRecursiveLock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsRecursiveLock {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSRecursiveLock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRecursiveLock> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRecursiveLock) -> bool {
        let _ = other;
        match self.absent {}
    }
}
