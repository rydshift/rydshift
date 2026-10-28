// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLock {
    /// `Foundation.NSLock.try()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "try()"))]
    pub fn try_(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSLock.lock(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock(before:)"))]
    pub fn lock_before(&self, limit: &Date) -> bool {
        let _ = limit;
        match self.absent {}
    }

    /// `Foundation.NSLock.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSLock.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSLock.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLock {
        platform.never()
    }

    /// `Foundation.NSLock.lock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock()"))]
    pub fn lock(&self) {
        match self.absent {}
    }

    /// `Foundation.NSLock.unlock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unlock()"))]
    pub fn unlock(&self) {
        match self.absent {}
    }
}

/// `Foundation.NSLogicalTest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSLogicalTest",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsLogicalTest {
    pub(crate) absent: Absent,
}

impl Clone for NsLogicalTest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLogicalTest {
    /// The value as a `Foundation.NSScriptWhoseTest`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_whose_test(&self) -> NsScriptWhoseTest {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSLogicalTest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLogicalTest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLogicalTest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLogicalTest {
    /// `Foundation.NSLogicalTest.init(andTestWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(andTestWith:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_and_test_with(platform: Platform, sub_tests: &[&NsSpecifierTest]) -> NsLogicalTest {
        let _ = sub_tests;
        platform.never()
    }

    /// `Foundation.NSLogicalTest.init(orTestWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(orTestWith:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_or_test_with(platform: Platform, sub_tests: &[&NsSpecifierTest]) -> NsLogicalTest {
        let _ = sub_tests;
        platform.never()
    }

    /// `Foundation.NSLogicalTest.init(notTestWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(notTestWith:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_not_test_with(platform: Platform, sub_test: &NsScriptWhoseTest) -> NsLogicalTest {
        let _ = sub_test;
        platform.never()
    }

    /// `Foundation.NSLogicalTest.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsLogicalTest {
        platform.never()
    }

    /// `Foundation.NSLogicalTest.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsLogicalTest> {
        let _ = in_coder;
        platform.never()
    }
}

/// `Foundation.NSMachPort`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMachPort"))]
pub struct NsMachPort {
    pub(crate) absent: Absent,
}

impl Clone for NsMachPort {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMachPort {
    /// The value as a `Foundation.Port`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_port(&self) -> Port {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMachPort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMachPort> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMachPort) -> bool {
        let _ = other;
        match self.absent {}
    }
}
