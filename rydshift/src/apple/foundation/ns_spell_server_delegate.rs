// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSSpellServerDelegate`, which a type conforms to through an adapter: `AnyNsSpellServerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSSpellServerDelegate")
)]
pub trait NsSpellServerDelegate: Sized + 'static {}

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

impl NsString {
    /// `Foundation.NSString.abbreviatingWithTildeInPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "abbreviatingWithTildeInPath")
    )]
    pub fn abbreviating_with_tilde_in_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.expandingTildeInPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "expandingTildeInPath"))]
    pub fn expanding_tilde_in_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.standardizingPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardizingPath"))]
    pub fn standardizing_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.resolvingSymlinksInPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resolvingSymlinksInPath"))]
    pub fn resolving_symlinks_in_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.strings(byAppendingPaths:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "strings(byAppendingPaths:)"))]
    pub fn strings(&self, paths: &[&str]) -> Vec<String> {
        let _ = paths;
        match self.absent {}
    }

    /// `Foundation.NSString.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSString.character(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "character(at:)"))]
    pub fn character(&self, index: isize) -> u16 {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSString.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsString {
        platform.never()
    }

    /// `Foundation.NSString.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsString> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSString.substring(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(from:)"))]
    pub fn substring_from(&self, from: isize) -> String {
        let _ = from;
        match self.absent {}
    }
}
