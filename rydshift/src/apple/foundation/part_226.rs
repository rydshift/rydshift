// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.NSUbiquitousKeyValueStore.didChangeExternallyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeExternallyNotification")
    )]
    pub fn did_change_externally_notification(platform: Platform) -> NsNotificationName {
        platform.never()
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
    pub(crate) absent: Absent,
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

    /// `Foundation.NSUniqueIDSpecifier.init(containerClassDescription:containerSpecifier:key:uniqueID:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:uniqueID:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key_unique_id(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
        unique_id: &NsObject,
    ) -> NsUniqueIdSpecifier {
        let _ = (class_desc, container, property, unique_id);
        platform.never()
    }

    /// `Foundation.NSUniqueIDSpecifier.init(descriptor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(descriptor:)", available = "macOS 15.0")
    )]
    pub fn with_descriptor(
        platform: Platform,
        descriptor: &NsAppleEventDescriptor,
    ) -> Option<NsUniqueIdSpecifier> {
        let _ = descriptor;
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

/// `Foundation.NSUserActivity`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSUserActivity"))]
pub struct NsUserActivity {
    pub(crate) absent: Absent,
}

impl Clone for NsUserActivity {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserActivity {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSUserActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserActivity> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserActivity) -> bool {
        let _ = other;
        match self.absent {}
    }
}
