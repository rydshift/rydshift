// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsUserActivity {
    /// `Foundation.NSUserActivity.init(activityType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(activityType:)"))]
    pub fn with_activity_type(platform: Platform, activity_type: &str) -> NsUserActivity {
        let _ = activity_type;
        platform.never()
    }

    /// `Foundation.NSUserActivity.activityType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activityType"))]
    pub fn activity_type(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.needsSave`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsSave"))]
    pub fn needs_save(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.needsSave`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsSave", set))]
    pub fn set_needs_save(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.webpageURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "webpageURL"))]
    pub fn webpage_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.webpageURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "webpageURL", set))]
    pub fn set_webpage_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.referrerURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referrerURL"))]
    pub fn referrer_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.referrerURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referrerURL", set))]
    pub fn set_referrer_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }
}
