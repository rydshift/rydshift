// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSDeviceDescriptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDeviceDescriptionKey")
)]
pub struct NsDeviceDescriptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsDeviceDescriptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDeviceDescriptionKey {
    /// `AppKit.NSDeviceDescriptionKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsDeviceDescriptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsDeviceDescriptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.resolution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "resolution"))]
    pub fn resolution(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.colorSpaceName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorSpaceName"))]
    pub fn color_space_name(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.bitsPerSample`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bitsPerSample"))]
    pub fn bits_per_sample(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.isScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isScreen"))]
    pub fn is_screen(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.isPrinter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isPrinter"))]
    pub fn is_printer(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "size"))]
    pub fn size(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }
}

/// `AppKit.NSDictionaryController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDictionaryController")
)]
pub struct NsDictionaryController {
    pub(crate) absent: Absent,
}

impl Clone for NsDictionaryController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDictionaryController {
    /// The value as a `AppKit.NSArrayController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_array_controller(&self) -> NsArrayController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSObjectController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object_controller(&self) -> NsObjectController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_controller(&self) -> NsController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDictionaryController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDictionaryController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDictionaryController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
