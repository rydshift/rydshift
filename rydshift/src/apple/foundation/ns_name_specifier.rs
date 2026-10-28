// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSNameSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSNameSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsNameSpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsNameSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsNameSpecifier {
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

    /// The value, where `object` is a `Foundation.NSNameSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsNameSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsNameSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsNameSpecifier {
    /// `Foundation.NSNameSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsNameSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSNameSpecifier.init(containerClassDescription:containerSpecifier:key:name:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:name:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key_name(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
        name: &str,
    ) -> NsNameSpecifier {
        let _ = (class_desc, container, property, name);
        platform.never()
    }

    /// `Foundation.NSNameSpecifier.name`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "name", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NSNameSpecifier.name`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "name", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSNameSpecifier.init(containerSpecifier:key:)`.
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
    ) -> NsNameSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSNameSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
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
    ) -> NsNameSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSNameSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsNameSpecifier {
        platform.never()
    }
}

/// `Foundation.NSNotification`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSNotification"))]
pub struct NsNotification {
    pub(crate) absent: Absent,
}

impl Clone for NsNotification {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsNotification {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSNotification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsNotification> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsNotification) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsNotification {
    /// `Foundation.NSNotification.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsNotificationName {
        match self.absent {}
    }

    /// `Foundation.NSNotification.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsNotification> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSNotification.init(name:object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:object:)"))]
    pub fn with_name_object(
        platform: Platform,
        a_name: &NsNotificationName,
        an_object: Option<&NsObject>,
    ) -> NsNotification {
        let _ = (a_name, an_object);
        platform.never()
    }

    /// `Foundation.NSNotification.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsNotification {
        platform.never()
    }
}

/// `Foundation.NSNotification.Name`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSNotification.Name")
)]
pub struct NsNotificationName {
    pub(crate) absent: Absent,
}

impl Clone for NsNotificationName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
