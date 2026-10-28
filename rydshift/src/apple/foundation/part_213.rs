// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSortOptions {
    /// `Foundation.NSSortOptions.concurrent`.
    pub const CONCURRENT: NsSortOptions = NsSortOptions(1);

    /// `Foundation.NSSortOptions.stable`.
    pub const STABLE: NsSortOptions = NsSortOptions(16);
}

/// `Foundation.NSSpecifierTest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSSpecifierTest",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsSpecifierTest {
    pub(crate) absent: Absent,
}

impl Clone for NsSpecifierTest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSpecifierTest {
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

    /// The value, where `object` is a `Foundation.NSSpecifierTest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSpecifierTest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSpecifierTest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSpecifierTest {
    /// `Foundation.NSSpecifierTest.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsSpecifierTest> {
        let _ = in_coder;
        platform.never()
    }
}

/// `Foundation.NSSpellServer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSSpellServer",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsSpellServer {
    pub(crate) absent: Absent,
}

impl Clone for NsSpellServer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSpellServer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSSpellServer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSpellServer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSpellServer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSpellServer {
    /// `Foundation.NSSpellServer.delegate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delegate", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn delegate(&self) -> Option<AnyNsSpellServerDelegate> {
        match self.absent {}
    }

    /// Sets `Foundation.NSSpellServer.delegate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "delegate",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_delegate(&self, value: Option<&AnyNsSpellServerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSSpellServer.registerLanguage(_:byVendor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "registerLanguage(_:byVendor:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn register_language(&self, language: Option<&str>, vendor: Option<&str>) -> bool {
        let _ = (language, vendor);
        match self.absent {}
    }

    /// `Foundation.NSSpellServer.isWord(inUserDictionaries:caseSensitive:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isWord(inUserDictionaries:caseSensitive:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_word(&self, word: &str, flag: bool) -> bool {
        let _ = (word, flag);
        match self.absent {}
    }

    /// `Foundation.NSSpellServer.run()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "run()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn run(&self) {
        match self.absent {}
    }

    /// `Foundation.NSSpellServer.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsSpellServer {
        platform.never()
    }
}

/// `any Foundation.NSSpellServerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "Foundation.NSSpellServerDelegate",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct AnyNsSpellServerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSpellServerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSpellServerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSpellServerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSpellServerDelegate {
    /// An object that conforms to `Foundation.NSSpellServerDelegate` by `value`'s impl of `NsSpellServerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSpellServerDelegate>(main: MainThread, value: T) -> AnyNsSpellServerDelegate {
        let _ = value;
        main.never()
    }
}
