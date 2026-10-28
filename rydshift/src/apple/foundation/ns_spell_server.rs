// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSSpellServer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSSpellServer",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsSpellServer {
    absent: Absent,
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
    absent: Absent,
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

impl NsString {
    /// `Foundation.NSString.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string_ns_string(platform: Platform, a_string: &NsString) -> NsString {
        let _ = a_string;
        platform.never()
    }

    /// `Foundation.NSString.path(withComponents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "path(withComponents:)")
    )]
    pub fn path(platform: Platform, components: &[&str]) -> String {
        let _ = components;
        platform.never()
    }

    /// `Foundation.NSString.pathComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponents"))]
    pub fn path_components(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSString.isAbsolutePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAbsolutePath"))]
    pub fn is_absolute_path(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSString.lastPathComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastPathComponent"))]
    pub fn last_path_component(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.deletingLastPathComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deletingLastPathComponent"))]
    pub fn deleting_last_path_component(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.appendingPathComponent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendingPathComponent(_:)"))]
    pub fn appending_path_component(&self, str: &str) -> String {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.pathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathExtension"))]
    pub fn path_extension(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.deletingPathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deletingPathExtension"))]
    pub fn deleting_path_extension(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.appendingPathExtension(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendingPathExtension(_:)"))]
    pub fn appending_path_extension(&self, str: &str) -> Option<String> {
        let _ = str;
        match self.absent {}
    }
}
