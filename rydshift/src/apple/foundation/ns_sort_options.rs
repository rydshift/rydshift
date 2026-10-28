// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSSortOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSSortOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSortOptions(pub usize);

impl NsSortOptions {
    /// `Foundation.NSSortOptions.concurrent`.
    pub const CONCURRENT: NsSortOptions = NsSortOptions(1);

    /// `Foundation.NSSortOptions.stable`.
    pub const STABLE: NsSortOptions = NsSortOptions(16);
}

impl std::ops::BitOr for NsSortOptions {
    type Output = NsSortOptions;

    fn bitor(self, other: NsSortOptions) -> NsSortOptions {
        NsSortOptions(self.0 | other.0)
    }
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

/// `Foundation.NSString`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString"))]
pub struct NsString {
    pub(crate) absent: Absent,
}

impl Clone for NsString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsString {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsString> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsString) -> bool {
        let _ = other;
        match self.absent {}
    }
}
