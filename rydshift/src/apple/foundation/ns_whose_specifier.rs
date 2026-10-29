// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSWhoseSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSWhoseSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsWhoseSpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsWhoseSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWhoseSpecifier {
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

    /// The value, where `object` is a `Foundation.NSWhoseSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWhoseSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWhoseSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsWhoseSpecifier {
    /// `Foundation.NSWhoseSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsWhoseSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSWhoseSpecifier.init(containerClassDescription:containerSpecifier:key:test:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:test:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key_test(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
        test: &NsScriptWhoseTest,
    ) -> NsWhoseSpecifier {
        let _ = (class_desc, container, property, test);
        platform.never()
    }

    /// `Foundation.NSWhoseSpecifier.test`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "test", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn test(&self) -> NsScriptWhoseTest {
        match self.absent {}
    }

    /// Sets `Foundation.NSWhoseSpecifier.test`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "test", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_test(&self, value: &NsScriptWhoseTest) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSWhoseSpecifier.startSubelementIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "startSubelementIndex",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn start_subelement_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSWhoseSpecifier.startSubelementIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "startSubelementIndex",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_start_subelement_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSWhoseSpecifier.endSubelementIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "endSubelementIndex",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn end_subelement_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSWhoseSpecifier.endSubelementIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "endSubelementIndex",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_end_subelement_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSWhoseSpecifier.init(descriptor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(descriptor:)", available = "macOS 15.0")
    )]
    pub fn with_descriptor(
        platform: Platform,
        descriptor: &NsAppleEventDescriptor,
    ) -> Option<NsWhoseSpecifier> {
        let _ = descriptor;
        platform.never()
    }

    /// `Foundation.NSWhoseSpecifier.init(containerSpecifier:key:)`.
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
    ) -> NsWhoseSpecifier {
        let _ = (container, property);
        platform.never()
    }
}

impl NsWhoseSpecifier {
    /// `Foundation.NSWhoseSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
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
    ) -> NsWhoseSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSWhoseSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsWhoseSpecifier {
        platform.never()
    }
}
