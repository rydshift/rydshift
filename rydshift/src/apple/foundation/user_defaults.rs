// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UserDefaults`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UserDefaults"))]
pub struct UserDefaults {
    pub(crate) absent: Absent,
}

impl Clone for UserDefaults {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UserDefaults {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.UserDefaults`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UserDefaults> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UserDefaults) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UserDefaults {
    /// `Foundation.UserDefaults.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> UserDefaults {
        platform.never()
    }

    /// `Foundation.UserDefaults.resetStandardUserDefaults()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "resetStandardUserDefaults()")
    )]
    pub fn reset_standard_user_defaults(platform: Platform) {
        platform.never()
    }

    /// `Foundation.UserDefaults.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UserDefaults {
        platform.never()
    }

    /// `Foundation.UserDefaults.init(suiteName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(suiteName:)"))]
    pub fn with_suite_name(platform: Platform, suitename: Option<&str>) -> Option<UserDefaults> {
        let _ = suitename;
        platform.never()
    }

    /// `Foundation.UserDefaults.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_option_ns_object(&self, value: Option<&NsObject>, default_name: &str) {
        let _ = (value, default_name);
        match self.absent {}
    }

    /// `Foundation.UserDefaults.removeObject(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(forKey:)"))]
    pub fn remove_object(&self, default_name: &str) {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.string(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(forKey:)"))]
    pub fn string(&self, default_name: &str) -> Option<String> {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.data(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(forKey:)"))]
    pub fn data(&self, default_name: &str) -> Option<Vec<u8>> {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.stringArray(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stringArray(forKey:)"))]
    pub fn string_array(&self, default_name: &str) -> Option<Vec<String>> {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.integer(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "integer(forKey:)"))]
    pub fn integer(&self, default_name: &str) -> isize {
        let _ = default_name;
        match self.absent {}
    }
}

impl UserDefaults {
    /// `Foundation.UserDefaults.float(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "float(forKey:)"))]
    pub fn float(&self, default_name: &str) -> f32 {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.double(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "double(forKey:)"))]
    pub fn double(&self, default_name: &str) -> f64 {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.bool(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bool(forKey:)"))]
    pub fn bool(&self, default_name: &str) -> bool {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.url(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "url(forKey:)"))]
    pub fn url(&self, default_name: &str) -> Option<Url> {
        let _ = default_name;
        match self.absent {}
    }

    /// `Foundation.UserDefaults.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_isize(&self, value: isize, default_name: &str) {
        let _ = (value, default_name);
        match self.absent {}
    }

    /// `Foundation.UserDefaults.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_f32(&self, value: f32, default_name: &str) {
        let _ = (value, default_name);
        match self.absent {}
    }

    /// `Foundation.UserDefaults.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_f64(&self, value: f64, default_name: &str) {
        let _ = (value, default_name);
        match self.absent {}
    }

    /// `Foundation.UserDefaults.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_bool(&self, value: bool, default_name: &str) {
        let _ = (value, default_name);
        match self.absent {}
    }

    /// `Foundation.UserDefaults.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_option_url(&self, url: Option<&Url>, default_name: &str) {
        let _ = (url, default_name);
        match self.absent {}
    }

    /// `Foundation.UserDefaults.addSuite(named:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addSuite(named:)"))]
    pub fn add_suite(&self, suite_name: &str) {
        let _ = suite_name;
        match self.absent {}
    }
}
