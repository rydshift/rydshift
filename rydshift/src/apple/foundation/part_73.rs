// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.mutableArrayValue(forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableArrayValue(forKeyPath:)")
    )]
    pub fn mutable_array_value_for_key_path(&self, key_path: &str) -> NsMutableArray {
        let _ = key_path;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.setValue(_:forUndefinedKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setValue(_:forUndefinedKey:)")
    )]
    pub fn set_value_for_undefined_key(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.setNilValueForKey(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNilValueForKey(_:)"))]
    pub fn set_nil_value_for_key(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.load()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "load()"))]
    pub fn load(platform: Platform) {
        platform.never()
    }

    /// `ObjectiveC.NSObject.initialize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "initialize()"))]
    pub fn initialize(platform: Platform) {
        platform.never()
    }

    /// `ObjectiveC.NSObject.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsObject {
        platform.never()
    }

    /// `ObjectiveC.NSObject.hash()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "hash()"))]
    pub fn hash(platform: Platform) -> isize {
        platform.never()
    }

    /// `ObjectiveC.NSObject.isEqual(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(_:)"))]
    pub fn is_equal(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.hash`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hash"))]
    pub fn hash_(&self) -> isize {
        match self.absent {}
    }
}

impl NsObject {
    /// `ObjectiveC.NSObject.isProxy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isProxy()"))]
    pub fn is_proxy(&self) -> bool {
        match self.absent {}
    }
}

/// `Foundation.NSOrthography`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSOrthography"))]
pub struct NsOrthography {
    pub(crate) absent: Absent,
}

impl Clone for NsOrthography {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsOrthography {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSOrthography`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOrthography> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOrthography) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsOrthography {
    /// `Foundation.NSOrthography.dominantScript`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dominantScript"))]
    pub fn dominant_script(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsOrthography> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSOrthography.languages(forScript:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "languages(forScript:)"))]
    pub fn languages(&self, script: &str) -> Option<Vec<String>> {
        let _ = script;
        match self.absent {}
    }

    /// `Foundation.NSOrthography.dominantLanguage(forScript:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dominantLanguage(forScript:)")
    )]
    pub fn dominant_language_for_script(&self, script: &str) -> Option<String> {
        let _ = script;
        match self.absent {}
    }

    /// `Foundation.NSOrthography.dominantLanguage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dominantLanguage"))]
    pub fn dominant_language(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.allScripts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allScripts"))]
    pub fn all_scripts(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.allLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allLanguages"))]
    pub fn all_languages(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.defaultOrthography(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "defaultOrthography(forLanguage:)")
    )]
    pub fn default_orthography(platform: Platform, language: &str) -> NsOrthography {
        let _ = language;
        platform.never()
    }

    /// `Foundation.NSOrthography.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsOrthography {
        platform.never()
    }

    /// `Foundation.NSOrthography.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsOrthography {
    /// `Foundation.NSOrthography.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
