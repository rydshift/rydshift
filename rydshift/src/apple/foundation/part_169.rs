// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPointerArray {
    /// `Foundation.NSPointerArray.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPointerArray {
        platform.never()
    }
}

/// `Foundation.NSPointerFunctions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSPointerFunctions")
)]
pub struct NsPointerFunctions {
    absent: Absent,
}

impl Clone for NsPointerFunctions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPointerFunctions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPointerFunctions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPointerFunctions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPointerFunctions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPointerFunctions {
    /// `Foundation.NSPointerFunctions.init(options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(options:)"))]
    pub fn with_options(
        platform: Platform,
        options: NsPointerFunctionsOptions,
    ) -> NsPointerFunctions {
        let _ = options;
        platform.never()
    }

    /// `Foundation.NSPointerFunctions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPointerFunctions {
        platform.never()
    }
}

/// `Foundation.NSPointerFunctions.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSPointerFunctions.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPointerFunctionsOptions(pub usize);

impl NsPointerFunctionsOptions {
    /// `Foundation.NSPointerFunctions.Options.strongMemory`.
    pub const STRONG_MEMORY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(0);

    /// `Foundation.NSPointerFunctions.Options.opaqueMemory`.
    pub const OPAQUE_MEMORY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(2);

    /// `Foundation.NSPointerFunctions.Options.mallocMemory`.
    pub const MALLOC_MEMORY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(3);

    /// `Foundation.NSPointerFunctions.Options.machVirtualMemory`.
    pub const MACH_VIRTUAL_MEMORY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(4);

    /// `Foundation.NSPointerFunctions.Options.weakMemory`.
    pub const WEAK_MEMORY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(5);

    /// `Foundation.NSPointerFunctions.Options.objectPersonality`.
    pub const OBJECT_PERSONALITY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(0);

    /// `Foundation.NSPointerFunctions.Options.opaquePersonality`.
    pub const OPAQUE_PERSONALITY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(256);

    /// `Foundation.NSPointerFunctions.Options.objectPointerPersonality`.
    pub const OBJECT_POINTER_PERSONALITY: NsPointerFunctionsOptions =
        NsPointerFunctionsOptions(512);

    /// `Foundation.NSPointerFunctions.Options.cStringPersonality`.
    pub const C_STRING_PERSONALITY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(768);

    /// `Foundation.NSPointerFunctions.Options.structPersonality`.
    pub const STRUCT_PERSONALITY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(1024);

    /// `Foundation.NSPointerFunctions.Options.integerPersonality`.
    pub const INTEGER_PERSONALITY: NsPointerFunctionsOptions = NsPointerFunctionsOptions(1280);

    /// `Foundation.NSPointerFunctions.Options.copyIn`.
    pub const COPY_IN: NsPointerFunctionsOptions = NsPointerFunctionsOptions(65536);
}

impl std::ops::BitOr for NsPointerFunctionsOptions {
    type Output = NsPointerFunctionsOptions;

    fn bitor(self, other: NsPointerFunctionsOptions) -> NsPointerFunctionsOptions {
        NsPointerFunctionsOptions(self.0 | other.0)
    }
}

/// `Foundation.NSPositionalSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSPositionalSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsPositionalSpecifier {
    absent: Absent,
}

impl Clone for NsPositionalSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPositionalSpecifier {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPositionalSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPositionalSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPositionalSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}
