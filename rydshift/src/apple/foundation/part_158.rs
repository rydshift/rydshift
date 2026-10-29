// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsIndexSpecifier {
    /// `Foundation.NSIndexSpecifier.init(containerClassDescription:containerSpecifier:key:index:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:index:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key_index(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
        index: isize,
    ) -> NsIndexSpecifier {
        let _ = (class_desc, container, property, index);
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.index`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "index", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn index_(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSIndexSpecifier.index`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "index", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSIndexSpecifier.init(descriptor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(descriptor:)", available = "macOS 15.0")
    )]
    pub fn with_descriptor(
        platform: Platform,
        descriptor: &NsAppleEventDescriptor,
    ) -> Option<NsIndexSpecifier> {
        let _ = descriptor;
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.init(containerSpecifier:key:)`.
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
    ) -> NsIndexSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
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
    ) -> NsIndexSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsIndexSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsIndexSpecifier {
        platform.never()
    }
}

/// `Foundation.NSItemProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSItemProvider"))]
pub struct NsItemProvider {
    pub(crate) absent: Absent,
}

impl Clone for NsItemProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsItemProvider {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSItemProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsItemProvider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsItemProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}
