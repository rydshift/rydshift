// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScriptSuiteRegistry {
    /// `Foundation.NSScriptSuiteRegistry.shared()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "shared()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn shared(platform: Platform) -> NsScriptSuiteRegistry {
        platform.never()
    }

    /// `Foundation.NSScriptSuiteRegistry.setShared(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "setShared(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_shared(platform: Platform, registry: &NsScriptSuiteRegistry) {
        let _ = registry;
        platform.never()
    }

    /// `Foundation.NSScriptSuiteRegistry.loadSuites(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "loadSuites(from:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn load_suites(&self, bundle: &Bundle) {
        let _ = bundle;
        match self.absent {}
    }

    /// `Foundation.NSScriptSuiteRegistry.register(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "register(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn register_ns_script_class_description(
        &self,
        class_description: &NsScriptClassDescription,
    ) {
        let _ = class_description;
        match self.absent {}
    }

    /// `Foundation.NSScriptSuiteRegistry.register(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "register(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn register_ns_script_command_description(
        &self,
        command_description: &NsScriptCommandDescription,
    ) {
        let _ = command_description;
        match self.absent {}
    }

    /// `Foundation.NSScriptSuiteRegistry.suiteNames`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "suiteNames", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn suite_names(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSScriptSuiteRegistry.bundle(forSuite:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "bundle(forSuite:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn bundle(&self, suite_name: &str) -> Option<Bundle> {
        let _ = suite_name;
        match self.absent {}
    }

    /// `Foundation.NSScriptSuiteRegistry.aeteResource(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "aeteResource(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn aete_resource(&self, language_name: &str) -> Option<Vec<u8>> {
        let _ = language_name;
        match self.absent {}
    }

    /// `Foundation.NSScriptSuiteRegistry.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsScriptSuiteRegistry {
        platform.never()
    }
}

/// `Foundation.NSScriptWhoseTest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSScriptWhoseTest",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsScriptWhoseTest {
    pub(crate) absent: Absent,
}

impl Clone for NsScriptWhoseTest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScriptWhoseTest {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSScriptWhoseTest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScriptWhoseTest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScriptWhoseTest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScriptWhoseTest {
    /// `Foundation.NSScriptWhoseTest.isTrue()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isTrue()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn is_true(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSScriptWhoseTest.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsScriptWhoseTest {
        platform.never()
    }

    /// `Foundation.NSScriptWhoseTest.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsScriptWhoseTest> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSScriptWhoseTest.encode(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(with:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `any Foundation.NSSecureCoding`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "Foundation.NSSecureCoding"))]
pub struct AnyNsSecureCoding {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSecureCoding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSecureCoding {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSecureCoding) -> bool {
        let _ = other;
        match self.absent {}
    }
}
