// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDictionaryController {
    /// `AppKit.NSDictionaryController.newObject()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "newObject()"))]
    pub fn new_object(&self) -> NsDictionaryControllerKeyValuePair {
        match self.absent {}
    }

    /// `AppKit.NSDictionaryController.initialKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "initialKey"))]
    pub fn initial_key(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSDictionaryController.initialKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "initialKey", set))]
    pub fn set_initial_key(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDictionaryController.includedKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includedKeys"))]
    pub fn included_keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDictionaryController.includedKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includedKeys", set))]
    pub fn set_included_keys(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDictionaryController.excludedKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "excludedKeys"))]
    pub fn excluded_keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDictionaryController.excludedKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "excludedKeys", set))]
    pub fn set_excluded_keys(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDictionaryController.localizedKeyTable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedKeyTable"))]
    pub fn localized_key_table(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDictionaryController.localizedKeyTable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedKeyTable", set))]
    pub fn set_localized_key_table(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDictionaryController.init(content:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(content:)"))]
    pub fn with_content(platform: Platform, content: Option<&NsObject>) -> NsDictionaryController {
        let _ = content;
        platform.never()
    }
}

impl NsDictionaryController {
    /// `AppKit.NSDictionaryController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDictionaryController> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSDictionaryController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDictionaryController {
        platform.never()
    }
}

/// `AppKit.NSDictionaryControllerKeyValuePair`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDictionaryControllerKeyValuePair")
)]
pub struct NsDictionaryControllerKeyValuePair {
    pub(crate) absent: Absent,
}

impl Clone for NsDictionaryControllerKeyValuePair {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDictionaryControllerKeyValuePair {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDictionaryControllerKeyValuePair`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDictionaryControllerKeyValuePair> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDictionaryControllerKeyValuePair) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDictionaryControllerKeyValuePair {
    /// `AppKit.NSDictionaryControllerKeyValuePair.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDictionaryControllerKeyValuePair.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key", set))]
    pub fn set_key(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDictionaryControllerKeyValuePair.localizedKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedKey"))]
    pub fn localized_key(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDictionaryControllerKeyValuePair.localizedKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedKey", set))]
    pub fn set_localized_key(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDictionaryControllerKeyValuePair.isExplicitlyIncluded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExplicitlyIncluded"))]
    pub fn is_explicitly_included(&self) -> bool {
        match self.absent {}
    }
}

/// `AppKit.NSDiffableDataSourceSnapshotReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDiffableDataSourceSnapshotReference")
)]
pub struct NsDiffableDataSourceSnapshotReference {
    pub(crate) absent: Absent,
}

impl Clone for NsDiffableDataSourceSnapshotReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDiffableDataSourceSnapshotReference {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDiffableDataSourceSnapshotReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDiffableDataSourceSnapshotReference> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDiffableDataSourceSnapshotReference) -> bool {
        let _ = other;
        match self.absent {}
    }
}
