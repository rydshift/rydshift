// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUbiquitousKeyValueStore {
    /// `Foundation.NSUbiquitousKeyValueStore.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsUbiquitousKeyValueStore {
        platform.never()
    }

    /// `Foundation.NSUbiquitousKeyValueStore.removeObject(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(forKey:)"))]
    pub fn remove_object(&self, a_key: &str) {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.string(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(forKey:)"))]
    pub fn string(&self, a_key: &str) -> Option<String> {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.data(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(forKey:)"))]
    pub fn data(&self, a_key: &str) -> Option<Vec<u8>> {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.longLong(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "longLong(forKey:)"))]
    pub fn long_long(&self, a_key: &str) -> i64 {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.double(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "double(forKey:)"))]
    pub fn double(&self, a_key: &str) -> f64 {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.bool(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bool(forKey:)"))]
    pub fn bool(&self, a_key: &str) -> bool {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_option_str(&self, a_string: Option<&str>, a_key: &str) {
        let _ = (a_string, a_key);
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_option_u8(&self, a_data: Option<&[u8]>, a_key: &str) {
        let _ = (a_data, a_key);
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_i64(&self, value: i64, a_key: &str) {
        let _ = (value, a_key);
        match self.absent {}
    }
}

impl NsUbiquitousKeyValueStore {
    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_f64(&self, value: f64, a_key: &str) {
        let _ = (value, a_key);
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_bool(&self, value: bool, a_key: &str) {
        let _ = (value, a_key);
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.synchronize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "synchronize()"))]
    pub fn synchronize(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsUbiquitousKeyValueStore {
        platform.never()
    }
}

/// `Foundation.NSUniqueIDSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSUniqueIDSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsUniqueIdSpecifier {
    absent: Absent,
}

impl Clone for NsUniqueIdSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUniqueIdSpecifier {
    /// The value as a `Foundation.NSScriptObjectSpecifier`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSUniqueIDSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUniqueIdSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUniqueIdSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsUniqueIdSpecifier {
    /// `Foundation.NSUniqueIDSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsUniqueIdSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSUniqueIDSpecifier.init(containerSpecifier:key:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerSpecifier:key:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_specifier_key(
        platform: Platform,
        container: &NsScriptObjectSpecifier,
        property: &str,
    ) -> NsUniqueIdSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSUniqueIDSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
    ) -> NsUniqueIdSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSUniqueIDSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsUniqueIdSpecifier {
        platform.never()
    }
}
