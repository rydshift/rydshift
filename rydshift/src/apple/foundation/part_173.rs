// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRandomSpecifier {
    /// `Foundation.NSRandomSpecifier.init(containerSpecifier:key:)`.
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
    ) -> NsRandomSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSRandomSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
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
    ) -> NsRandomSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSRandomSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsRandomSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSRandomSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsRandomSpecifier {
        platform.never()
    }
}

/// `Foundation.NSRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSRange"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "location"))]
    pub location: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "length"))]
    pub length: isize,
}

/// `Foundation.NSRangeSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSRangeSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsRangeSpecifier {
    absent: Absent,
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
