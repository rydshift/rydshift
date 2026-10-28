// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPropertySpecifier {
    /// `Foundation.NSPropertySpecifier.init(containerSpecifier:key:)`.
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
    ) -> NsPropertySpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSPropertySpecifier.init(containerClassDescription:containerSpecifier:key:)`.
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
    ) -> NsPropertySpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSPropertySpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsPropertySpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSPropertySpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsPropertySpecifier {
        platform.never()
    }
}

/// `Foundation.NSProtocolChecker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSProtocolChecker",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsProtocolChecker {
    absent: Absent,
}

impl Clone for NsProtocolChecker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsProtocolChecker {
    /// The value as a `Foundation.NSProxy`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_proxy(&self) -> NsProxy {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSProtocolChecker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsProxy) -> Option<NsProtocolChecker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsProtocolChecker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsProtocolChecker {
    /// `Foundation.NSProtocolChecker.target`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "target", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn target(&self) -> Option<NsObject> {
        match self.absent {}
    }
}

/// `Foundation.NSProxy`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSProxy"))]
pub struct NsProxy {
    absent: Absent,
}

impl Clone for NsProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsProxy {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsProxy) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsProxy {
    /// `Foundation.NSProxy.alloc()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "alloc()"))]
    pub fn alloc(platform: Platform) -> NsProxy {
        platform.never()
    }

    /// `Foundation.NSProxy.dealloc()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dealloc()"))]
    pub fn dealloc(&self) {
        match self.absent {}
    }

    /// `Foundation.NSProxy.finalize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finalize()"))]
    pub fn finalize(&self) {
        match self.absent {}
    }

    /// `Foundation.NSProxy.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSProxy.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.NSPurgeableData`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSPurgeableData"))]
pub struct NsPurgeableData {
    absent: Absent,
}

impl Clone for NsPurgeableData {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPurgeableData {
    /// The value as a `Foundation.NSMutableData`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_mutable_data(&self) -> NsMutableData {
        match self.absent {}
    }

    /// The value as a `Foundation.NSData`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_data(&self) -> NsData {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPurgeableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPurgeableData> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPurgeableData) -> bool {
        let _ = other;
        match self.absent {}
    }
}
