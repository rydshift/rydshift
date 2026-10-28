// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSLogicalTest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSLogicalTest",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsLogicalTest {
    absent: Absent,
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
    absent: Absent,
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

impl NsMachPort {
    /// `Foundation.NSMachPort.port(withMachPort:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "port(withMachPort:)"))]
    pub fn port_with_mach_port(platform: Platform, mach_port: u32) -> Port {
        let _ = mach_port;
        platform.never()
    }

    /// `Foundation.NSMachPort.init(machPort:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(machPort:)"))]
    pub fn with_mach_port(platform: Platform, mach_port: u32) -> NsMachPort {
        let _ = mach_port;
        platform.never()
    }

    /// `Foundation.NSMachPort.port(withMachPort:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "port(withMachPort:options:)")
    )]
    pub fn port_with_mach_port_options(
        platform: Platform,
        mach_port: u32,
        f: NsMachPortOptions,
    ) -> Port {
        let _ = (mach_port, f);
        platform.never()
    }

    /// `Foundation.NSMachPort.init(machPort:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(machPort:options:)"))]
    pub fn with_mach_port_options(
        platform: Platform,
        mach_port: u32,
        f: NsMachPortOptions,
    ) -> NsMachPort {
        let _ = (mach_port, f);
        platform.never()
    }

    /// `Foundation.NSMachPort.machPort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "machPort"))]
    pub fn mach_port(&self) -> u32 {
        match self.absent {}
    }

    /// `Foundation.NSMachPort.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMachPort> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMachPort.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMachPort {
        platform.never()
    }
}
